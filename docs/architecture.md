# Arquitetura

## Fluxo

```mermaid
flowchart LR
    Input[Pasta, arquivo ou stdin] --> CLI["CLI (src/cli.rs + src/main.rs)"]
    CLI --> Wav["Parser RIFF/WAVE (src/wav.rs)"]
    Wav --> Meta["Presença de metadados (guan/bext/LIST INFO)"]
    Wav --> Signal["SignalAnalyzer streaming O(1) (src/signal.rs)"]
    Signal --> Audit["Regras e Perfis (src/audit.rs)"]
    Meta --> Audit
    Audit --> Out[Texto ou JSONL 0.2]
```

O processo é local, offline, somente de leitura e mantém `unsafe_code = "forbid"` com **zero dependências externas**.

## Módulos

- `src/wav.rs`: validação do contêiner RIFF/WAVE (`PCM`, `IEEE_FLOAT`, `WAVE_FORMAT_EXTENSIBLE`), leitura bufferizada (`BufReader` 64 KiB) e detecção de presença de chunks de metadados com limite de 64 KiB.
- `src/signal.rs`: decodificação streaming para `[-1.0, 1.0]`, detecção de `PCM_CONSTANT`, DC offset, RMS/Peak/Crest Factor, clipping e runs contíguos (`>= 3` amostras por canal), ZCR, histograma fixo de 121 bins (janelas de 20 ms) para piso de ruído/SNR/atividade e dois filtros biquad Butterworth de 2ª ordem após bloqueador DC para partição de energia (`< 100 Hz`, `100–8000 Hz`, `> 8000 Hz`).
- `src/audit.rs`: perfis (`ecoacoustic`, `trap-acoustic`, `trap-vibration`), thresholds configuráveis e avaliação determinística de achados.
- `src/cli.rs` e `src/main.rs`: parsing de flags em qualquer ordem, travessia de diretórios sem seguir symlinks e serialização segura em texto/JSONL `0.2`.

## Invariantes e Complexidade

- Validação de limites RIFF e chunks precede qualquer leitura do payload `data`.
- Tempo por arquivo: $O(\text{tamanho do arquivo})$ em uma única passada sequencial com buffer de 64 KiB.
- Memória extra de sinal por arquivo: $O(\text{block\_align} + \text{canais} + 121)$ — independente da duração do áudio.
- Nenhum valor não finito (`NaN`, `Infinity`) é emitido no JSONL; amostras float não finitas são sanitizadas e contabilizadas como clipping.
- Nenhuma coordenada ou texto de chunk de metadado é armazenado ou exibido.
- Links simbólicos não são seguidos na recursão de diretórios.
