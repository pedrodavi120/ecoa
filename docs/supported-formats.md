# Formatos suportados

## Entrada atual

O parser aceita contêiner RIFF little-endian com tipo `WAVE`, um único chunk `fmt ` e um único chunk `data`. O chunk de formato precisa ter ao menos os 16 bytes básicos e usar o código PCM inteiro `1`. A largura de amostra aceita é 8, 16, 24 ou 32 bits.

O leitor verifica tamanho declarado, limites dos chunks, padding de palavra, taxa de bytes, alinhamento de bloco e se o chunk `data` termina em um quadro completo. Chunks desconhecidos são ignorados e não são expostos.

## Ainda não suportado

- `WAVE_FORMAT_IEEE_FLOAT` e `WAVE_FORMAT_EXTENSIBLE`.
- ADPCM ou outros codecs comprimidos.
- RIFX big-endian, RF64 e formatos sem RIFF clássico.
- Metadados BWF, iXML ou GUANO; localização embutida não é lida nem removida.
- Arquivos com múltiplos chunks `fmt ` ou `data`.

Um arquivo pode ser WAV válido e ainda ficar fora deste subconjunto. Nesse caso, Ecoa retorna erro e não tenta inferir o formato a partir da extensão.

## Base técnica

O parser segue os limites e a estrutura de chunks RIFF descritos pela [documentação de RIFF da Microsoft](https://learn.microsoft.com/en-us/windows/win32/xaudio2/resource-interchange-file-format--riff-). Os campos PCM de taxa de bytes e alinhamento são validados segundo a definição de formato WAVE descrita por [McGill Audio Formats](https://www.mmsp.ece.mcgill.ca/Documents/AudioFormats/WAVE/WAVE.html). O suporte do Ecoa é deliberadamente menor que essas especificações completas.
