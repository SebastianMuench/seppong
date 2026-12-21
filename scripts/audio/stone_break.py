"""Stone Break — dry fracture and tumbling chips."""
import numpy as np
from scipy.signal import butter,sosfilt
from scipy.io.wavfile import write
rate=44100
rng=np.random.default_rng(954)
t=np.arange(round(rate*.315))/rate
mix=np.zeros_like(t)
def burst(start,lo,hi,duration,level):
    i=round(start*rate)
    u=t[:len(t)-i]
    x=sosfilt(butter(2,[lo,hi],fs=rate,btype='bandpass',output='sos'),rng.normal(size=u.size))
    mix[i:]+=level*x/x.std()*np.minimum(1,u/.00032)*np.exp(-u/duration)
# A solid impact with short, irregular resonances and almost no pitch movement.
burst(0,95,360,.030,.49)
burst(.001,380,1550,.016,.42)
burst(.002,1600,6100,.006,.29)
burst(.011,80,200,.038,.27)
for start,scale,amp in [(0,1,.46),(.008,.83,.33),(.024,1.34,.26),(.046,1.09,.19),(.084,1.75,.13),(.136,1.4,.085),(.205,2.4,.049)]:
    u=np.maximum(0,t-start)
    for hz,decay,g in [(296,.016,1),(512,.011,.76),(891,.009,.62),(1502,.005,.48)]:
        mix+=amp*g*np.sin(2*np.pi*hz*scale*u)*np.exp(-u/decay)
    burst(start,310*scale,1950*scale,.009,amp*.74)
# Short, increasingly sparse debris impacts.
for s in np.sort(rng.uniform(.09,.52,48)**2):
    f=rng.uniform(530,2500)
    burst(s,f*.48,f*2.7,rng.uniform(.002,.007),rng.uniform(.09,.28)*np.exp(-s/.093))
mix=np.tanh(.94*mix)*np.minimum(1,(t[-1]-t)/.035)
write('stone-break.wav',rate,(mix*21500).astype(np.int16))
