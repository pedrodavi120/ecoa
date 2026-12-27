# Privacidade e dados de campo

Gravações ambientais e de armadilhas agrícolas podem conter vozes, coordenadas, nomes de propriedades, espécies ameaçadas e identificadores internos. Trate mídia e metadados como dados sensíveis.

## O que Ecoa faz

- Processa arquivos localmente; não possui cliente HTTP, telemetria ou serviço remoto.
- Decodifica amostras apenas em streaming para calcular métricas físicas agregadas; nunca armazena ou exporta formas de onda.
- Detecta presença de chunks `guan` (GUANO), `bext` e `LIST`/`INFO` e, sob `--check-privacy`, sinaliza `LOCATION_METADATA_PRESENT` quando encontra marcadores de localização (`loc position:`, `loc elevation:`, `gps:`, `latitude:`, `longitude:`, `gps`, `lat`, `lon`, `location:`).
- Nunca armazena, registra ou imprime coordenadas ou valores brutos desses chunks.
- Em `audit` de pasta, emite caminhos relativos à raiz selecionada; em diagnósticos de erro, evita expor o conteúdo do áudio.
- Não grava nem modifica arquivos de origem.

## O que Ecoa não faz

- Não realiza anonimização nem remove metadados, coordenadas, vozes ou identificadores de arquivos.
- Não garante ausência absoluta de coordenadas em chunks desconhecidos, nomes de arquivo ou formatos proprietários.
- A busca de marcadores `lat`/`lon` em `LIST`/`INFO` é heurística e pode gerar falsos positivos em comentários textuais comuns; ela serve como alerta conservador de revisão.

Antes de publicar manifestos ou logs em CI público, revise nomes relativos de arquivo e pasta. Não adicione gravações reais, coordenadas ou nomes de locais sensíveis a issues, PRs ou testes.
