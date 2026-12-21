"""Seppong victory fanfare — Caps Off!. Run in output/audio."""
import numpy as np
from scipy.signal import butter,sosfilt
from scipy.io.wavfile import write
R=44100
q=60/150
N=int(R*q*16)
mix=np.zeros((N,2))
rng=np.random.default_rng(413)
def place(start,x,pan=0):
 i=round(start*R)%N
 y=x[:,None]*np.sqrt([1-pan,1+pan])
 n=min(N-i,len(x))
 mix[i:i+n]+=y[:n]
 mix[:len(x)-n]+=y[n:]
def beat(s):
 return q*(s/4+.008*(s%2==1))
def pitch(n):return 440*2**((n-69)/12)
tau=2*np.pi
def note(s,n,l,kind,vol=1,pan=0):
 d=l*q/4
 t=np.arange(int((d+.24)*R))/R
 a=tau*pitch(n)*t
 if kind=='lead':
  a+=.16*np.sin(tau*5*t)*np.minimum(t*4,1)+.26*np.exp(-95*t)
  x=.123*(np.sin(a+.75*np.exp(-8*t)*np.sin(2*a))+.26*np.sin(2*a)+.21*np.sin(3*a)+.09*np.sin(5*a))
  x*=.65+.35*np.exp(-8*t)
 elif kind=='chord':
  x=.046*np.sin(a+(1.6*np.exp(-14*t)+.23)*np.sin(a*2.002))*np.exp(-5*t)
 elif kind=='bell':
  x=.065*(np.sin(a+1.4*np.exp(-14*t)*np.sin(a*3))+.16*np.sin(2.01*a))*np.exp(-5*t)
 elif kind=='bass':
  x=.21*(np.sin(a+.46*np.exp(-12*t)*np.sin(a))+.35*np.sin(2*a)+.16*np.sin(3*a)+.075*np.sin(5*a))*(.64+.36*np.exp(-12*t))
 x*=vol*np.minimum(t/.005,1)*np.exp(-np.maximum(t-d,0)*(55 if kind!='bell' else 24))
 place(beat(s),x,pan)
 if kind in ('lead','bell'):
  place(beat(s)+q*.75,x*.18,.47)
  place(beat(s)+q*1.5,x*.075,-.48)
def drum(s,k,v=1):
 t=np.arange(int(.33*R))/R
 noise=rng.normal(size=len(t))
 if k=='kick':x=.41*np.sin(tau*(51*t+2.25*(1-np.exp(-58*t))))*np.exp(-17*t)
 if k=='snare':
  hiss=sosfilt(butter(2,[1200,8800],fs=R,btype='bandpass',output='sos'),noise)
  x=(.135*hiss+.13*np.sin(tau*(182*t+.48*(1-np.exp(-70*t))))*np.exp(-17*t))*np.exp(-18*t)
 if k=='hat':
  x=.046*sosfilt(butter(3,6800,fs=R,btype='high',output='sos'),noise)*np.exp(-(23 if s%16==14 else 68)*t)
 place(beat(s),x*v*np.minimum(t/.0015,1),-.28 if k=='hat' else 0)
def brass(s,n,d,v,pan):
 t=np.arange(int(R*(beat(d)+.35)))/R
 a=tau*pitch(n)*t+.12*np.sin(34*t)+.34*np.exp(-95*t)
 env=np.minimum(t*110,1)*np.exp(-22*np.maximum(t-beat(d),0))*(.65+.35*np.exp(-9*t))
 x=np.sin(a)+.43*np.sin(2*a)+.3*np.sin(3*a)+.16*np.sin(5*a)
 place(beat(s),v*.1*env*x,pan)
# The menu's first six notes, answered by ascending brass.
for s,n,d,h in [(0,76,2,72),(3,79,.8,76),(4,81,3,77),(8,84,2,81),(11,81,.8,77),(12,79,2,76),
                (16,74,1.5,71),(18,79,1.5,74),(20,83,2.4,79),(24,86,1.5,83),(26,83,1.6,79),
                (28,86,2.8,83),(32,88,14,84)]:
 note(s,n,d,'lead',.95)
 brass(s,n-12,d,.97,-.32)
 brass(s,h-12,d,.83,.32)
for s,root,chord in [(0,41,[57,60,64]),(8,41,[57,60,65]),(12,40,[55,60,64]),(16,43,[59,62,67]),(24,43,[59,62,65]),(28,43,[59,62,67]),(32,36,[55,60,64,67])]:
 drum(s,'kick',.84)
 note(s,root,14 if s==32 else 3.6,'bass',1)
 for i,n in enumerate(chord):
  note(s,n,4,'chord',.95,(-1)**i*.5)
  if s==32:brass(s,n,14,.62,(-1)**i*.55)
for s in [4,12,20,23,24,26,28,29,30,31,32]:
 drum(s,'snare',.55 if s<28 else .34+.12*(s-28))
for i,n in enumerate([60,64,67,72,76,79,84,88,91,96]):
 note(32+i,n,3,'bell',1.25-i*.05,(-1)**i*.55)
t=np.arange(R)/R
place(beat(32),.077*sosfilt(butter(2,5400,fs=R,btype='high',output='sos'),rng.normal(size=R))*np.exp(-5*t))
dry=mix.copy()
for i in range(1,16):
 k=int(R*(.043*i+.001*i*i))
 mix[k:]+=dry[:-k,::-1]*.135*.84**i
mix=np.tanh(1.34*mix)
mix*=.79/np.max(abs(mix))
mix=mix[:int(5.8*R)]
mix[-R//2:]*=np.linspace(1,0,R//2)[:,None]
write('caps-off.wav',R,(mix*32767).astype(np.int16))
