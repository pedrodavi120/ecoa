# Roadmap

O roadmap prioriza passos verificáveis antes de análise ecológica ou agronômica. Uma entrega só entra quando resolve um fluxo real, tem contrato documentado e não transforma saída de modelo em observação confirmada.

## 0.1 — Pré-voo ecoacústico local

- [x] Validar limites de RIFF/WAVE e chunks PCM.
- [x] Auditar arquivo, pasta ou lista explícita por `stdin`.
- [x] Detectar arquivo vazio e blocos PCM byte a byte constantes.
- [x] Emitir texto legível e JSON Lines para CI.
- [x] Cobrir parser e CLI com CI.
- [ ] Publicar a primeira tag após revisão humana e autenticação do repositório.

## 0.2 — Pré-voo físico para armadilhas inteligentes (acústicas e vibracionais)

- [x] I/O bufferizado (`BufReader` 64 KiB) em streaming com memória $O(1)$.
- [x] Suporte a `IEEE_FLOAT` (32/64-bit) e `WAVE_FORMAT_EXTENSIBLE` (PCM/Float).
- [x] Métricas físicas de sinal (clipping/runs, DC offset, crest factor, SNR dinâmico, atividade e bandas `<100 Hz`, `100–8000 Hz`, `>8000 Hz`).
- [x] Perfis `ecoacoustic`, `trap-acoustic` e `trap-vibration` com overrides via CLI.
- [x] Detecção de presença de chunks `guan`/`bext`/`LIST/INFO` e alerta `--check-privacy` sem vazamento de coordenadas.
- [x] Esquema JSONL versionado (`"0.2"`) compatível com campos de topo `0.1`.
- [ ] Validar limiares (`clipping`, `DC offset`, `crest factor`, `SNR`) em conjuntos reais não sensíveis de armadilhas MEMS e piezoelétricas.
- [ ] Medir throughput e uso de memória em lotes grandes.

## Fora do escopo atual

Classificação de espécies, índices ecológicos de biodiversidade, transcodificação, remoção/edição de chunks e inferência ML continuam fora do pré-voo até haver método de referência, protocolo de avaliação reproduzível e dados adequados licenciados para teste.
