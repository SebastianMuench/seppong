"""Brick Pop — one quick arcade crack and scattered fragments."""
import numpy as np
from scipy.signal import butter,sosfilt
from scipy.io.wavfile import write
rate=44100
t=np.arange(round(rate*.165))/rate
rng=np.random.default_rng(16)
phase=2*np.pi*(135*t+5.4*(1-np.exp(-82*t)))
sound=(np.sin(phase)+.27*np.sin(3*phase))*np.exp(-45*t)
for start,hz,gain,decay in [(0,2350,.82,.008),(.009,1310,.59,.012),(.021,3150,.49,.008),(.035,980,.38,.012),(.053,1880,.24,.009),(.079,1420,.14,.007)]:
    u=np.maximum(t-start,0)
    grit=sosfilt(butter(2,[hz*.6,hz*1.7],fs=rate,btype='bandpass',output='sos'),rng.normal(size=len(t)))
    tap=grit+.29*np.sign(np.sin(2*np.pi*hz*.51*u))
    sound+=gain*tap*np.minimum(1,u/.00035)*np.exp(-u/decay)
sound=np.round(80*np.tanh(1.13*sound))/80
sound*=np.minimum(1,t/.0004)*np.minimum(1,(t[-1]-t)/.018)
write('brick-pop.wav',rate,(sound*20500).astype(np.int16))
