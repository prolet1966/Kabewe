"""Optional USB transport for public wallpaper catalogs. Run on the ADB host."""
import socketserver, urllib.parse as parse, urllib.request as request
import urllib.error, struct, subprocess, threading, sys, re
ROUTES={
 'safebooru.org':r'/(index[.]php|(?:thumbnails|images)/[0-9]+/(?:thumbnail_)?[a-f0-9]+[.](?:png|jpg|webp))',
 'danbooru.donmai.us':r'/posts[.]json',
 'aibooru.online':r'/posts[.]json',
 'cdn.donmai.us':r'/(180x180|sample|original)/[a-f0-9]{2}/[a-f0-9]{2}/(sample-)?[a-f0-9]+[.](jpg|png|webp)',
 'cdn.aibooru.download':r'/(180x180|sample|original)/[a-f0-9]{2}/[a-f0-9]{2}/(sample-)?[a-f0-9]+[.](jpg|png|webp)',
 'yande.re':r'/post[.]json',
 'assets.yande.re':r'/data/preview/[a-f0-9]{2}/[a-f0-9]{2}/[a-f0-9]+[.]jpg',
 'files.yande.re':r'/(jpeg|image)/[a-f0-9]+/yande[.]re[\w.%()+-]+[.]jpg',
 'theanimegallery.com':r'/',
 'cdn.theanimegallery.com':r'/theanimegallery/[a-zA-Z0-9_-]+[.]webp',
 'konachan.net':r'/(post\.json|data/preview/[\w./-]+|image/[\w./%()+-]+)',
 'wallhaven.cc':r'/api/v1/search',
 'th.wallhaven.cc':r'/small/[a-z0-9]+/[a-z0-9]+\.jpg',
 'w.wallhaven.cc':r'/full/[a-z0-9]+/wallhaven-[a-z0-9]+\.(jpg|png|webp)',
 'www.pixiv.net':r'/ranking\.php',
 'i.pximg.net':r'/(c/[0-9]+x[0-9]+/)?img-master/img/[0-9/]+_p[0-9]+_master1200\.jpg'
}
def allowed(url):
 u=parse.urlsplit(url)
 if not (u.scheme=='https' and u.netloc in ROUTES and not u.fragment and re.fullmatch(ROUTES[u.netloc],u.path)):return False
 if '..' in parse.unquote(u.path) or len(u.query)>1024:return False
 q=parse.parse_qs(u.query)
 if u.path=='/index.php':
  return (set(q)==set('page s q json limit pid tags'.split()) and all(q[k]==[v] for k,v in dict(page='dapi',s='post',q='index',json='1',limit='12').items()) and len(q['pid'])==1 and q['pid'][0].isdigit() and len(q['tags'])==1 and re.fullmatch(r'[^\s:]{1,60}',q['tags'][0]) is not None)
 if u.path=='/posts.json'  or u.netloc=='yande.re':
  prefix='rating:s ' if u.netloc=='yande.re' else 'rating:g '
  return set(q)=={'limit','page','tags'} and q['limit']==['12'] and len(q['page'])==1 and q['page'][0].isdigit() and len(q['tags'])==1 and re.fullmatch(prefix+r'[^\s:]{1,60}',q['tags'][0]) is not None
 if u.path=='/post.json':return set(q)<=set(['tags','limit','page']) and q.get('tags',[''])[0].startswith('rating:safe') and q.get('limit')==['12']
 if u.path=='/api/v1/search':return set(q)<=set(['categories','purity','sorting','page','q']) and q.get('purity')==['100']
 if u.path=='/ranking.php':return set(q)<=set(['mode','content','format','p']) and q.get('mode',[''])[0] in ['daily','weekly','monthly'] and q.get('format')==['json']
 return not u.query
class Strict(request.HTTPRedirectHandler):
 def redirect_request(self,*args):return None
def fetch(url):
 if not allowed(url):raise ValueError('unsupported route')
 if parse.urlsplit(url).hostname=='www.pixiv.net':
  return subprocess.check_output(['curl','-q','--fail','--silent','--max-time','18','--max-filesize','2097152','--',url],timeout=20)
 headers={'User-Agent':'KabeweEngine/3.0 Android'}
 if parse.urlsplit(url).hostname=='i.pximg.net':headers['Referer']='https://www.pixiv.net/'
 with request.build_opener(Strict).open(request.Request(url,headers=headers),timeout=15) as resp:
  b=resp.read(16777217)
  if not b or len(b)>16777216:raise ValueError('size')
  return b
slots=threading.BoundedSemaphore(6)
class Fetch(socketserver.StreamRequestHandler):
 def handle(self):
  self.request.settimeout(20)
  if not slots.acquire(False):return
  try:
   url=self.rfile.readline(4097).decode('ascii').strip()
   if len(url)>4096:return
   try:
    b=fetch(url);n=len(b)
   except urllib.error.HTTPError as e:b=b'';n=-e.code
   except Exception:b=b'';n=-502
   print(parse.urlsplit(url).hostname,n,flush=True)
   self.wfile.write(struct.pack('>i',n));self.wfile.write(b)
  finally:slots.release()
if __name__=='__main__':
 with socketserver.ThreadingTCPServer(('127.0.0.1',0),Fetch) as srv:
  adb=['adb','reverse']
  subprocess.run(adb+['tcp:39481','tcp:'+str(srv.server_address[1])],check=True)
  print('USB connected. Ctrl+C to stop.',flush=True)
  try:srv.serve_forever()
  except KeyboardInterrupt:pass
  finally:subprocess.run(adb+['--remove','tcp:39481'])
