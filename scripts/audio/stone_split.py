"""Stone Split — compact two-stage fracture."""
import numpy as np
from scipy.signal import butter,sosfilt
from scipy.io.wavfile import write
rate=44100
rng=np.random.default_rng(954)
t=np.arange(round(rate*.225))/rate
mix=np.zeros_like(t)
def burst(start,lo,hi,duration,level):
    i=round(start*rate)
    u=t[:len(t)-i]
    x=sosfilt(butter(2,[lo,hi],fs=rate,btype='bandpass',output='sos'),rng.normal(size=u.size))
    mix[i:]+=level*x/x.std()*np.minimum(1,u/.00032)*np.exp(-u/duration)
# The first knock loads the brick, then a short crack splits it.
burst(0,125,480,.018,.37)
burst(0,710,2400,.005,.31)
burst(.013,1300,6200,.0036,.55)
burst(.014,390,1650,.009,.48)
burst(.015,95,275,.024,.50)
burst(.020,2100,4900,.002,.25)
for start,hz,gain in [(0,336,.43),(.013,223,.52),(.017,386,.26),(.043,557,.24),(.068,412,.18),(.112,703,.11),(.155,919,.054)]:
    u=np.maximum(t-start,0)
    for ratio,amp in [(1,1),(1.72,.72),(2.62,.45),(4.13,.27)]:
        mix+=gain*amp*np.sin(2*np.pi*hz*ratio*u)*np.exp(-u*(75+ratio*26))
    burst(start,hz,hz*4.5,.005,gain*.57)
for s in [.031,.035,.041,.046,.054,.067,.071,.085,.106,.111,.135,.158,.175]:
    f=rng.uniform(750,2000)
    burst(s,f*.65,f*2.7,.003,.26*np.exp(-s/.078))
mix=np.tanh(.94*mix)*np.minimum(1,(t[-1]-t)/.032)
write('stone-split.wav',rate,(mix*21500).astype(np.int16))
