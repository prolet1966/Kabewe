"""Run both self-contained ARM64 JNI libraries without a phone."""
from elftools.elf.elffile import ELFFile
from unicorn import Uc,UC_ARCH_ARM64,UC_MODE_ARM
from unicorn.arm64_const import UC_ARM64_REG_PC,UC_ARM64_REG_X0,UC_ARM64_REG_SP,UC_ARM64_REG_LR
import random,struct
def load(path):
 u=Uc(UC_ARCH_ARM64,UC_MODE_ARM)
 u.mem_map(0x100000,0x100000)
 with open(path,'rb') as f:
  elf=ELFFile(f)
  relocs=elf.get_section_by_name('.rela.dyn')
  for seg in elf.iter_segments():
   if seg['p_type']=='PT_LOAD':u.mem_write(0x100000+seg['p_vaddr'],seg.data())
  if relocs:
   for relocation in relocs.iter_relocations():
    assert relocation['r_info_type']==1027 # R_AARCH64_RELATIVE
    u.mem_write(0x100000+relocation['r_offset'],struct.pack('<Q',0x100000+relocation['r_addend']))
  names={s.name.split('_')[-1]:0x100000+s['st_value'] for s in elf.get_section_by_name('.dynsym').iter_symbols() if '_Core_' in s.name}
 def call(name,*args):
  u.reg_write(UC_ARM64_REG_LR,0x180000)
  u.reg_write(UC_ARM64_REG_SP,0x190000)
  for i,v in enumerate(args[:6]):u.reg_write(UC_ARM64_REG_X0+2+i,v)
  for i,v in enumerate(args[6:]):u.mem_write(0x190000+8*i,struct.pack('<q',v))
  u.emu_start(names[name],0x180000,count=50000)
  assert u.reg_read(UC_ARM64_REG_PC)==0x180000
  return u.reg_read(UC_ARM64_REG_X0)&((1<<(64 if name in ('day','delay') else 32))-1)
 return call
old=load('tests/baseline/alpha11.so')
new=load('build/libkabewe.so')
rng=random.Random(311)
r=rng.randrange
for method in ('day','delay','pick','sample','ridge'):
 bad=0
 for i in range(4000):
  n=r(1,2052)
  t=r(10**12) if i>6 else [0,1,2699999,2700000,2700001,86399999,86400000][i]
  args={'day':(t,n),'delay':(t,r(8),r(1,3000000000)),'pick':(n,r(n),t,r(8),2700000,r(3),r(2**63),r(-1000,1000)),'sample':(r(1,17000),r(1,10000),r(1,17000000),r(5)),'ridge':(r(4000),r(7),t)}[method]
  a,b=old(method,*args),new(method,*args)
  if a!=b:
   if bad<2:print(method,args,a,b)
   bad+=1
 print(method,4000-bad,'/ 4000')
 assert bad==0
