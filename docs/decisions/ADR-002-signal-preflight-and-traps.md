# ADR-002: Métricas físicas de pré-voo e perfis para armadilhas inteligentes

- **Status:** Aceita
- **Data:** 2026-12-27

## Contexto

O corte inicial do Ecoa ([ADR-001](ADR-001-scope.md)) validava apenas RIFF/WAVE PCM inteiro e quadros byte a byte constantes. Em campo — tanto em ecoacústica passiva quanto em armadilhas inteligentes acústicas/vibracionais (MEMS e piezoelétricas) voltadas ao Manejo Integrado de Pragas (MIP) — a maior perda de tempo e acurácia em pipelines ocorre antes da classificação:

- **Saturação (clipping)** por rajadas de vento, chuva ou impactos mecânicos na armadilha ou substrato.
- **Deriva de nível contínuo (DC offset)** causada por transdutores piezoelétricos com variação térmica ou bias de ADC.
- **Dominância de baixa frequência (`< 100 Hz`)** mascarando frequências de batimento de asas (*wingbeat*), estridulação ou mastigação/locomoção larval (`100 Hz – 8 kHz`).
- **Baixa atividade dinâmica / piso de ruído elevado**, com baixo *crest factor* e SNR dinâmico insuficiente para distinguir impulsos transientes de ruído estacionário.
- **Formatos não-PCM inteiro** (`IEEE_FLOAT` 32/64-bit e `WAVE_FORMAT_EXTENSIBLE`) emitidos por DAQs, arrays de microfones e pipelines Python/MATLAB.
- **Vazamento acidental de geolocalização** em chunks `guan` (GUANO) ou `LIST`/`INFO` ao compartilhar manifestos e amostras em CI.

As decisões técnicas deste ADR foram fundamentadas em:
- SolloAgro / ESALQ-USP e Embrapa — uso de armadilhas inteligentes e monitoramento remoto no MIP.
- *InsectSound1000* (Branding et al., *Scientific Data*, 2023; `Jelt0/InsectSound1000Tools`) — pré-processamento por energia em janelas e filtragem passa-alta para sons de insetos.
- *HumBugDB* (`HumBug-Mosquito/HumBugDB`) — detecção acústica de insetos voadores sob ruído de campo.
- *QUT Ecoacoustics EMU* (`QutEcoacoustics/emu`) — inspeção e pré-voo de gravações e metadados de gravadores de campo.
- Biotremologia de pragas com sensores MEMS/piezoelétricos — uso de *crest factor*, impulsos transientes, clipping e DC offset para triagem de qualidade.
- Especificação GUANO (`riggsd/guano-spec`) — convenções de metadados embarcados em WAV.

## Decisão

1. **Expandir o parser RIFF/WAVE sem dependências externas** para aceitar `WAVE_FORMAT_PCM` (8/16/24/32-bit), `WAVE_FORMAT_IEEE_FLOAT` (32/64-bit) e `WAVE_FORMAT_EXTENSIBLE` (PCM/Float), usando leitura em streaming com `BufReader` de 64 KiB.
2. **Calcular métricas físicas em streaming com memória $O(1)$** (sem armazenar a forma de onda em memória):
   - `dc_offset`, `peak_amplitude`/`peak_dbfs`, `rms_amplitude`/`rms_dbfs`, `crest_factor_db`.
   - `clipped_samples`, `clipped_runs` (`>= 3` amostras saturadas contíguas por canal), `clipping_ratio`.
   - `zero_crossing_rate_hz`.
   - Histograma de 121 bins (`-120` a `0 dBFS`) em janelas de 20 ms para estimar `noise_floor_dbfs` (p20), `active_level_dbfs` (p95), `estimated_snr_db` e `activity_ratio`.
   - Partição de energia em três bandas via filtros Butterworth biquad de 2ª ordem após remoção de DC: `< 100 Hz`, `100 Hz – 8 kHz` e `> 8 kHz`.
3. **Introduzir perfis de auditoria configuráveis** (`ecoacoustic`, `trap-acoustic`, `trap-vibration`) e overrides via CLI, mantendo a classificação de espécies **explicitamente fora do escopo**.
4. **Detectar presença de metadados sensíveis (`guan`, `bext`, `LIST`/`INFO`)** com busca case-insensitive limitada a 64 KiB por chunk, sem jamais armazenar ou imprimir valores ou coordenadas.
5. **Versionar o esquema JSONL como `"0.2"`**, preservando compatibilidade com os campos de topo da versão `0.1` (`file`, `status`, `channels`, `sample_rate_hz`, `bit_depth`, `frames`, `duration_seconds`, `code`, `message`).

## Consequências

- O Ecoa passa a detectar falhas físicas reais de campo e armadilhas inteligentes antes do consumo de horas de GPU/inferência.
- O binário permanece leve, offline, auditável, `unsafe_code = "forbid"` e com zero dependências externas.
- Os achados são **avisos de qualidade de sinal para triagem**, não diagnóstico biológico nem classificação taxonômica.
- Transcodificação, remoção/edição de chunks, leitura de valores GUANO e modelos ML continuam fora do escopo até haver método de referência e protocolo de validação próprio.
