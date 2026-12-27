# Glossário

- **Chunk:** unidade RIFF composta por identificador, tamanho, conteúdo e possível byte de padding.
- **PCM / IEEE Float / Extensible:** representações de áudio sem compressão em RIFF/WAVE. Ecoa suporta PCM inteiro (8, 16, 24 ou 32 bits), IEEE Float (32 ou 64 bits) e `WAVE_FORMAT_EXTENSIBLE` (`0xFFFE`) com subformato PCM ou IEEE Float.
- **Frame / quadro:** conjunto de uma amostra por canal no mesmo instante.
- **Clipping:** saturação do sinal quando amostras atingem o limite de amplitude (extremos inteiros ou `|s| >= 0.999` normalizado), gerando distorção harmônica — comum sob vento forte ou impactos mecânicos em armadilhas.
- **DC Offset:** deslocamento contínuo da média das amostras em relação ao zero (`0.0`), frequentemente causado por deriva térmica de transdutores piezoelétricos ou bias de ADC.
- **Crest Factor:** razão em dB entre o valor de pico e o RMS do sinal. Ajuda a diferenciar impulsos transientes (batimento de asas, mastigação ou estridulação) de ruído estacionário.
- **GUANO:** *Grand Unified Acoustic Notation Ontology*, formato aberto de metadados embutidos em WAV (`guan`) usado em monitoramento acústico; Ecoa detecta apenas sua presença e marcadores de localização, sem ler ou exibir valores.
- **Manifesto:** inventário versionado que relaciona gravações e metadados; ainda não faz parte da saída atual.
- **Observação:** registro de pesquisa validado por um protocolo ou pesquisador. Ecoa não cria observações a partir de áudio.
