"""One bottle-cap strike against the glass paddle."""
import numpy as np
from scipy.signal import butter,sosfilt
from scipy.io.wavfile import write
rate=44100
t=np.arange(round(rate*.24))/rate
rng=np.random.default_rng(42)
# Inharmonic glass resonances, with a split fundamental and a brief cap rattle.
sound=np.zeros_like(t)
for hz,gain,decay in [(398,.32,.017),(1120,.84,.061),(1132,.34,.049),(1931,.57,.038),(2778,.36,.027),(3990,.24,.019),(6331,.13,.012)]:
    sound+=gain*np.sin(2*np.pi*hz*t)*np.exp(-t/decay)
noise=sosfilt(butter(2,[900,8400],fs=rate,btype='bandpass',output='sos'),rng.standard_normal(len(t)))
sound+=noise*(.83*np.exp(-t/.0021)+.19*np.exp(-abs(t-.005)/.001))
sound*=np.minimum(1,t/.00045)*np.minimum(1,(t[-1]-t)/.036)
sound=np.tanh(.51*sound)
sound*=.64/max(abs(sound))
write('paddle-clink.wav',rate,(sound*32767).astype(np.int16))
