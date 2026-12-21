"""Seppong levels 5–6 — Pixel Parade. Run in output/audio."""
import numpy as np
from scipy.signal import butter,sosfilt
from scipy.io.wavfile import write
R=44100
q=60/140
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
  phase=tau*(54*t+2.35*(1-np.exp(-43*t))+.34*(1-np.exp(-470*t)))
  x=.46*np.tanh(1.65*np.sin(phase))*np.exp(-8*t)*np.minimum(t*1600,1)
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
def chip(s,n,d,v=1,bright=1):
 t=clock(beat(d)+.19)
 a=tau*pitch(n)*t+.48*(1-np.exp(-90*t))+.17*np.sin(32*t)*np.minimum(3*t,1)
 env=np.minimum(t*280,1)*(.67+.33*np.exp(-15*t))*np.exp(-np.maximum(t-beat(d),0)*30)
 # Pulse and saw layers with a fast filter sweep.
 for detune,pan in [(.995,-.63),(1.005,.63)]:
  wave=np.zeros_like(t)
  for k in range(1,14):
   amp=(.55+.45*np.sin(k*np.pi*.34))*np.exp(-k*(.042+.23*(1-np.exp(-14*t)))/bright)
   wave+=amp*np.sin(k*detune*a)/k
  x=.098*v*np.tanh(wave*1.48)*env
  place(beat(s),x,pan)
  place(beat(s+3),x*.23,-pan)
  place(beat(s+6),x*.09,pan)
def arp(s,n,v,pan):
 t=clock(.24)
 a=tau*pitch(n)*t
 x=(np.sin(a)+.32*np.sin(3*a)+.16*np.sin(5*a))*np.exp(-19*t)*np.minimum(t*600,1)
 place(beat(s),.077*v*x,pan)
 place(beat(s+3),.023*v*x,-pan)
def sweep(s,length):
 t=clock(beat(length))
 u=t/t[-1]
 x=sosfilt(butter(2,[2000,9800],fs=R,btype='bandpass',output='sos'),rng.normal(size=len(t)))
 place(beat(s),.069*x*u**2*np.minimum((1-u)*30,1))
# Two bars of call, two bars of response. Each event is a sixteenth, pitch, duration.
call=[(0,69,2.4),(3,76,1.3),(6,72,1.5),(9,71,1.2),(11,69,2.7),(15,64,.8)]
answer=[(2,69,1.2),(4,72,2.4),(8,76,1.5),(11,79,1.1),(13,76,1.9)]
hooks=[call,answer,[(0,69,2.4),(3,76,1.3),(6,72,1.5),(9,71,1.2),(11,69,3.8)],
 [(2,67,1.3),(5,69,1.4),(8,72,1.2),(10,71,3.7)],
 call,[(2,69,1.2),(4,72,2.4),(8,76,1.5),(11,79,1.1),(13,81,2.5)],
 [(0,77,2.3),(3,76,1.2),(6,74,1.5),(9,72,1.2),(11,69,3.3)],
 [(0,71,1.3),(3,74,1.5),(6,76,3.4),(12,68,1.5),(14,71,1.1)]]
for bar in range(32):
 s=16*bar
 p=bar%8
 root=[33,33,41,43,33,33,38,40][p]
 minor=root in (33,38)
 br=16<=bar<20
 build=20<=bar<24
 for j in range(0,16,4):
  if not br and not (bar in (23,31) and j>=8):
   hit(s+j,'kick')
   bass(s+j+2,root,1.63,.98)
   if bar>=8 and j in [4,12]:bass(s+j+1,root+12,.65,.43)
  if not br:
   hit(s+j+2,'hat',.92)
   if p%2 or bar>=24:hit(s+j+3,'hat',.37)
  if j%8==4 and not br:hit(s+j,'clap',.92)
 if build:
  for j in range(0,16,[4,2,1,1][p-4]):hit(s+j,'roll',.26+.56*(s+j-320)/64)
 if bar in (7,15,31):
  for j in [10,13,14,15]:hit(s+j,'roll',.58)
 if bar>=8:
  tones=[0,7,12,3 if minor else 4,7,12,15 if minor else 16,7]
  for j in range(0,16,1 if bar>=24 or build else 2):
   arp(s+j,root+24+tones[j%8 if bar>=24 or build else j//2],.80 if br else .49,(-1)**(j//2)*.55)
 for j,n,d in hooks[p]:
  if bar==23 and j>=8:continue
  if br or build:
   if j>=9:continue
   chip(s+j,n,d,.62,.34+.06*p)
  else:
   chip(s+j,n,d,1,1 if bar>=8 else .8)
   if bar>=24:chip(s+j,n-12,d,.46,.74)
for s in [112,352,496]:sweep(s,32 if s==352 else 16)
dry=mix.copy()
for delay,g in [(.036,.065),(.058,.05),(.083,.03)]:mix+=g*np.roll(dry[:,::-1],round(R*delay),axis=0)
mix=np.tanh(1.25*mix)
mix*=.79/np.max(abs(mix))
write('pixel-parade.wav',R,(mix*32767).astype(np.int16))
print('seconds',N/R,'loop step',mix[0]-mix[-1])
