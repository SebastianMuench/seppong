"""Beer Fountain activation — a cap snaps off and the foam rushes up."""
import numpy as np
from scipy.io.wavfile import write
from scipy.signal import butter,sosfilt
rate=44100
rng=np.random.default_rng(42)
t=np.arange(round(rate*1.35))/rate
def noise(lo,hi):
    return sosfilt(butter(2,[lo,hi],fs=rate,btype='bandpass',output='sos'),rng.normal(size=len(t)))
def age(s):
    return np.maximum(t-s,0)
mix=.44*noise(1400,8000)*np.exp(-220*t)
u=age(.009)
mix+=.85*np.sin(2*np.pi*(192*u+3.1*(1-np.exp(-65*u))))*np.exp(-42*u)
for hz,a in [(1170,.24),(1913,.16),(3482,.1)]:
    mix+=a*np.sin(2*np.pi*hz*u)*np.exp(-24*u)
u=age(.024)
mix+=(.19*noise(3100,11700)+.09*noise(750,3200))*(1-np.exp(-40*u))*np.exp(-3.1*u)
for s in np.sort(rng.uniform(.15,1.08,105)**2):
    i=round(s*rate)
    b=t[:min(4400,len(t)-i)]
    hz=rng.uniform(440,2450)
    env=(1-np.exp(-1500*b))*np.exp(-b*(42+hz*.035))
    mix[i:i+len(b)]+=rng.uniform(.035,.14)*np.exp(-1.6*s)*env*np.sin(2*np.pi*hz*(b+5*b*b))
mix=np.tanh(1.45*mix)*np.minimum(1,t/.0003)*np.minimum(1,(t[-1]-t)/.16)
write('fountain-fizz.wav',rate,(mix*22800).astype(np.int16))
