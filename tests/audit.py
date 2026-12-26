from pathlib import Path
import zipfile, re, subprocess, os, hashlib, sys
root=Path(__file__).resolve().parents[1]
os.chdir(root)
os.environ["PATH"]=str(Path(os.getenv("JAVA_HOME",Path.home()/"tools/jdk21"))/"bin")+":"+os.environ["PATH"]
bt=Path(os.environ.get('SDK',Path.home()/'tools/android-sdk'))/'build-tools/35.0.0'
apk=Path('build/Kabewe-3.0.3-arm64.apk')
def output(*args):
 return subprocess.check_output(args,text=True)
def inspect(path):
 s=output(bt/'apksigner','verify','--print-certs',path)
 cert=re.search(r'SHA-256 digest: (\w+)',s)[1]
 info=output(bt/'aapt2','dump','badging',path).splitlines()
 return cert,[l for l in info if l.startswith(('uses-permission:','minSdkVersion:', 'targetSdkVersion:', 'launchable-activity:', 'native-code:'))]
digest=hashlib.sha256(apk.read_bytes()).hexdigest()
assert not list(Path('android').rglob('*.java'))
assert digest in Path('build/sha256.txt').read_text()
print('PASS signed APK',digest)
if len(sys.argv)>1:
 old=Path(sys.argv[1])
 assert inspect(apk)==inspect(old)
 print('PASS same certificate, permissions, Android targets, launcher and ABI as baseline')
with zipfile.ZipFile(apk) as z:
 assert not z.testzip()
 paths=set(z.namelist())
 assert not any(p.endswith(('.p12','.jks','.keystore','.java','.rs','.pem')) or 'pass' in p for p in paths)
 assert [x for x in paths if x.endswith('.so')]==['lib/arm64-v8a/libkabewe.so']
 assert z.read('lib/arm64-v8a/libkabewe.so')==Path('build/libkabewe.so').read_bytes()
 assert b'QaService' not in z.read('classes.dex')
 assert 'QaService'.encode('utf-16-le') not in z.read('AndroidManifest.xml')
 print('PASS production APK content',sorted(paths))
names=set(re.findall(r'Java_app_kabewe_engine_\w+',output('readelf','-Ws','build/libkabewe.so')))
required=set()
def mangle(s):
 return ''.join({'/':'_','_':'_1',';':'_2','[':'_3'}.get(c,c if c.isalnum() else '_0%04x'%ord(c)) for c in s)
# Inspect the actual DEX after D8 desugaring, including overloaded callbacks.
dump=output(bt/'dexdump',apk)
methods=re.findall(r"\(in L(app/kabewe/engine/[^;]+);\)\s+name\s+: '([^']+)'\s+type\s+: '\(([^)]*)\)[^']+'\s+access\s+:[^\n]*\bNATIVE\b",dump)
assert methods
for owner,method,params in methods:
 short='Java_'+mangle(owner)+'_'+mangle(method)
 long=short+'__'+mangle(params)
 match=short if short in names else long
 assert match not in required,match
 required.add(match)
assert required==names,required^names
print('PASS',len(names),'native DEX declarations match Rust exports')
if len(sys.argv)>1:
 def declared_members(dex):
  # Compare signatures across D8 versions, excluding synthetic adapters and
  # the generated resource constants (the app references XML resources directly).
  pattern=r"\(in L(app/kabewe/engine/[^;]+);\)\s+name\s+: '([^']+)'\s+type\s+: '([^']+)'\s+access\s+: [^\n]*"
  return {(owner,name,desc) for owner,name,desc in re.findall(pattern,dex)
          if '$$' not in owner and not re.search(r'/R(?:\$|$)',owner)
          and not name.startswith(('lambda$', '$','access$', '-$$'))}
 baseline=declared_members(output(bt/'dexdump',old))
 assert baseline and baseline<=declared_members(dump),baseline-declared_members(dump)
 print('PASS',len(baseline),'baseline app field and method signatures preserved')
 with zipfile.ZipFile(apk) as new,zipfile.ZipFile(old) as previous:
  resources={p for p in previous.namelist() if p.startswith('res/') or p=='resources.arsc'}
  for p in resources: assert previous.read(p)==new.read(p),p
  print('PASS',len(resources),'resource files byte-identical')
