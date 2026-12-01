# chimera sing

The CHIMERA voice as one program: it reads lyrics and writes the singing to a WAV file. It needs
nothing beside itself and no internet.

```
chimera sing <out> "lyrics" [en|pt] [male|female|child] [wave|arpeggio|sway|flat] [bpm]
```

- `<out>`: the file's name; `.wav` is added.
- `en` (the default) reads English from the CMU Pronouncing Dictionary carried inside the program;
  `pt` reads Brazilian Portuguese from spelling rules.
- The body sets the voice: `male` (the default), `female`, `child`.
- The tune is a shape, not a song: one note per syllable, started again at each comma or full stop,
  whose last syllable is held for two beats. `wave` (the default) goes up and down the scale.
- `bpm`: beats a minute, 30 to 240 (96 if not given).

```
chimera sing garota "Olha que coisa mais linda, mais cheia de graça" pt female
chimera sing hello "hello there my friend" en male arpeggio 100
```

It prints the length, the peak and the syllables it read. Ten seconds of singing take about three
to make on a laptop.

On macOS and Windows the system may refuse to open a program it did not get from a store: on
macOS, right-click it and choose Open the first time, or run `xattr -d com.apple.quarantine chimera`;
on Windows, choose "More info" and "Run anyway". The files are not signed.

## Em português

O programa lê uma letra e grava o canto num arquivo WAV. Não precisa de mais nada ao lado dele nem
de internet. Abra o terminal na pasta onde ele está e escreva:

```
./chimera sing garota "Olha que coisa mais linda, mais cheia de graça" pt female
```

No Windows, `chimera.exe sing …`. O `pt` diz que a letra é em português do Brasil; depois vêm a voz
(`male`, `female` ou `child`), o desenho da melodia (`wave`, `arpeggio`, `sway` ou `flat`: desenhos
para ouvir a voz se mover, não canções) e as batidas por minuto. A pronúncia do português ainda
não foi avaliada de ouvido por ninguém além de quem a escreveu.

CHIMERA is by Jameson Hodge, MIT licence (see LICENSE). The Portuguese front end was added in this
fork. English pronunciations come from the CMU Pronouncing Dictionary (see CMUDICT-LICENSE.txt).
