"""Seppong levels 5–6 — Pixel Parade — After Dark. Run in output/audio."""
import numpy as np
from scipy.signal import butter,sosfilt
from scipy.io.wavfile import write
R=44100
q=60/136
N=int(R*q*128)
mix=np.zeros((N,2))
rng=np.random.default_rng(413)
def place(start,x,pan=0):
 i=round(start*R)%N
 y=x[:,None]*np.sqrt([1-pan,1+pan])
 n=min(N-i,len(x))
 mix[i:i+n]+=y[:n]
 mix[:len(x)-n]+=y[n:]
tau=2*np.pi
def beat(s):return q*s/4
def pitch(n):return 440*2**((n-69)/12)
def clock(d):return np.arange(round(R*d))/R
def hit(s,kind,v=1):
 t=clock(.42)
 if kind=='kick':
  phase=tau*(47*t+2.35*(1-np.exp(-43*t))+.34*(1-np.exp(-470*t)))
  x=.46*np.tanh(1.65*np.sin(phase))*np.exp(-7*t)*np.minimum(t*1600,1)
  place(beat(s),v*x)
  return
 noise=rng.normal(size=len(t))
 if kind=='clap':
  x=sosfilt(butter(2,[900,8400],fs=R,btype='bandpass',output='sos'),noise)
  env=sum(np.exp(-260*abs(t-k)) for k in [.004,.013,.024])+.48*np.exp(-19*t)
  place(beat(s),.131*v*x*env,.09)
 elif kind=='hat':
  x=sosfilt(butter(2,7000,fs=R,btype='high',output='sos'),noise)
  place(beat(s),.068*v*x*np.exp(-(17 if s%4==2 else 81)*t),-.22)
 elif kind=='roll':
  x=.1*noise+.15*np.sin(tau*(185*t+.78*(1-np.exp(-120*t))))
  place(beat(s),v*x*np.exp(-29*t))
def bass(s,n,d,v=1):
 t=clock(beat(d)+.06)
 a=tau*pitch(n)*t
 x=np.sin(a)+.47*np.sin(2*a)+.24*np.sin(3*a)+.14*np.sin(4*a)
 x=.27*v*np.tanh(1.45*x)*np.minimum(t*220,1)*np.exp(-np.maximum(t-beat(d),0)*79)
 place(beat(s),x)
def horn(s,n,d,level,openness):
 t=clock(beat(d)+.28)
 f=pitch(n)
 # Short pitch scoop and a moving resonance over detuned chip waves.
 env=(1-np.exp(-300*t))*(.71+.29*np.exp(-13*t))*np.exp(-np.maximum(t-beat(d),0)*27)
 for detune,pan in [(1.,0),(.994,-.8),(1.006,.8)]:
  a=tau*f*detune*(t-.0018*(1-np.exp(-78*t)))
  cutoff=openness*(710+1850*np.exp(-12*t)+340*np.exp(-4*t))
  x=np.zeros_like(t)
  for h in range(1,17):
   r=h*f/cutoff
   gain=(1+1.6*np.exp(-((r-.91)/.19)**2))/(1+r**5)
   x+=np.sin(a*h)*gain*(.83+.33*np.sin(h*1.6))/h
  x=np.round(np.tanh(x*1.22)*96)/96
  x*=env*level*(.155 if pan==0 else .069)
  place(beat(s),x,pan)
  for delay,g in [(3,.24),(6,.12),(9,.055)]:
   place(beat(s+delay),x*g,(-1)**delay*.56)
def wash(s,beats):
 t=clock(beats*q)
 u=t/t[-1]
 hiss=sosfilt(butter(2,[1800,8500],fs=R,btype='bandpass',output='sos'),rng.normal(size=len(t)))
 place(beat(s),hiss*.072*u**2*np.minimum(1,90*(1-u)))
def tick(s):
 t=clock(.11)
 a=tau*(670*t+.76*(1-np.exp(-180*t)))
 place(beat(s),.062*np.sin(a+1.3*np.sin(1.47*a))*np.exp(-44*t),.43)
# Two-bar call with space for the dotted-eighth echoes.
call=[(0,66,2.6),(5,66,1.2),(7,69,1.6),(10,73,3.8)]
answer=[(1,71,1.4),(4,69,2.4),(9,64,1.3),(12,66,2.6)]
turn=[(1,76,1.4),(4,73,2.4),(9,71,1.3),(12,69,2.6)]
for bar in range(32):
 s=bar*16
 breakbeat=16<=bar<24
 root=30
 for j in range(0,16,4):
  if not breakbeat:
   hit(s+j,'kick',1.04)
   bass(s+j+2,root,1.74,1.06)
   if (8<=bar<16 or bar>=24) and j in [4,12]:bass(s+j+1,root+12,.64,.41)
  if not breakbeat or bar>=20:
   hit(s+j+2,'hat',.87)
   if bar%8>=4 or bar>=24:hit(s+j+3,'hat',.29)
  if j%8==4 and not breakbeat:hit(s+j,'clap',.96)
 if bar in range(8,16) or bar>=24:
  for j in (3,7,13):tick(s+j)
 if 20<=bar<=23:
  for j in range(0,16,[4,2,1,1][bar-20]):
   if s+j<381:hit(s+j,'roll',.22+.61*(s+j-320)/64)
 if bar in [7,15,31]:
  for j in (11,14,15):hit(s+j,'roll',.39 if j!=15 else .66)
 phrase=call if bar%2==0 else (turn if bar%8 in [3,7] else answer)
 openness=.9 if bar<16 else (.28+.13*(bar-16) if breakbeat else 1.18)
 for j,n,d in phrase:
  if bar in [15,23,31] and j>=8:continue
  if 12<=bar<=15 and j>6:continue
  horn(s+j,n,d,.92,openness)
  if bar>=24 and j in [0,4,10]:horn(s+j,n-12,d,.43,.65)
 if 16<=bar<24:
  t=clock(q*4)
  g=.045*np.minimum(1,8*t)*np.minimum(1,9*(t[-1]-t))
  for k,key in enumerate([42,49,57]):
   place(beat(s),g*np.sin(tau*pitch(key)*t),.5*(k-1))
wash(112,4)
wash(320,15)
dry=mix.copy()
for delay,g in [(.032,.065),(.051,.042),(.091,.027)]:mix+=g*np.roll(dry[:,::-1],round(R*delay),axis=0)
mix=np.tanh(1.23*mix)
mix*=.78/np.max(abs(mix))
write('after-dark.wav',R,(mix*32767).astype(np.int16))
print('seconds',N/R,'loop step',mix[0]-mix[-1])
