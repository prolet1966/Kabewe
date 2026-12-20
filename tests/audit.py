from pathlib import Path
import zipfile, re, subprocess, os, hashlib, sys
root=Path(__file__).resolve().parents[1]
os.chdir(root)
os.environ["PATH"]=str(Path(os.getenv("JAVA_HOME",Path.home()/"tools/jdk21"))/"bin")+":"+os.environ["PATH"]
bt=Path(os.environ.get('SDK',Path.home()/'tools/android-sdk'))/'build-tools/35.0.0'
apk=Path('build/Kabewe-3.0.2-arm64.apk')
def output(*args):
 return subprocess.check_output(args,text=True)
def inspect(path):
 s=output(bt/'apksigner','verify','--print-certs',path)
 cert=re.search(r'SHA-256 digest: (\w+)',s)[1]
 info=output(bt/'aapt2','dump','badging',path).splitlines()
 return cert,[l for l in info if l.startswith(('uses-permission:','minSdkVersion:', 'targetSdkVersion:', 'launchable-activity:', 'native-code:'))]
digest=hashlib.sha256(apk.read_bytes()).hexdigest()
assert digest in Path('reports/device.txt').read_text()
assert digest in Path('reports/sha256.txt').read_text()
print('PASS tested APK',digest)
if len(sys.argv)>1:
 old=Path(sys.argv[1])
 assert inspect(apk)==inspect(old)
 print('PASS same certificate, permissions, Android targets, launcher and ABI as alpha.11')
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
for p in Path('android/src/app/kabewe/engine').glob('*.java'):
 for m in re.findall(r'\bnative\s+\w+\s+(\w+)\(',p.read_text()):
  required.add('Java_app_kabewe_engine_'+p.stem+'_'+m)
assert required==names,(required^names)
print('PASS',len(names),'JNI exports match Java declarations')
