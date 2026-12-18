<p align="center">
  <img src="assets/logo-horizontal.png" alt="Ecoa" width="190">
</p>

<p align="center"><strong>Uma entrada local, reproduzível e cuidadosa para gravações ambientais.</strong></p>

<p align="center">
  <img src="assets/cover.png" alt="Gravador acústico passivo em uma borda de floresta ao amanhecer">
</p>

Ecoa é uma ferramenta de linha de comando em Rust para inspecionar e inventariar gravações WAV de monitoramento ambiental. A primeira versão valida metadados do contêiner PCM e emite JSON Lines para pipelines locais. Ela não envia áudio, não lê os valores das amostras e não classifica espécies.

> **Estado:** protótipo funcional em desenvolvimento inicial. O parser cobre somente WAV RIFF com PCM inteiro e ainda não é um catalogador acústico completo.

## Por que existe

Gravações de campo podem ser grandes, conter metadados sensíveis e alimentar análises que precisam ser reproduzíveis. Ecoa começa por uma etapa pequena e verificável: confirmar os limites do arquivo, obter parâmetros básicos de áudio e produzir um inventário legível por máquina, sem introduzir modelos ou inferências ecológicas.

## O que funciona hoje

- Inspeciona um arquivo WAV ou percorre recursivamente uma pasta.
- Aceita áudio PCM inteiro de 8, 16, 24 ou 32 bits.
- Verifica limites RIFF, chunks, canais, taxa de amostragem, alinhamento e duração.
- Produz um objeto JSON por arquivo válido; erros vão para `stderr`.
- Ordena os arquivos encontrados e não segue links simbólicos.
- Usa apenas a biblioteca padrão do Rust e não faz chamadas de rede.

## Início rápido

Requisitos: Rust 1.75 ou superior e Cargo.

```sh
cargo run -- inspect caminho/para/gravacao.wav
cargo run -- scan caminho/para/gravacoes
```

`scan` encontra arquivos com extensão `.wav` sem diferenciar maiúsculas de minúsculas. O comando pode emitir zero linhas se a pasta não contiver WAVs. Um arquivo inválido gera diagnóstico em `stderr`; a varredura continua pelos outros arquivos e termina com código diferente de zero se houve falha.

Para instalar a versão local como comando:

```sh
cargo install --path .
ecoa inspect caminho/para/gravacao.wav
```

## Contrato da saída

Cada linha em `stdout` é um objeto JSON independente com estes campos:

| Campo | Significado |
| --- | --- |
| `file` | Nome do arquivo em `inspect`; caminho relativo à pasta em `scan` |
| `channels` | Número de canais informado pelo arquivo |
| `sample_rate_hz` | Taxa de amostragem em hertz |
| `bit_depth` | Bits por amostra PCM |
| `frames` | Quadros completos de áudio, sem decodificar as amostras |
| `duration_seconds` | Duração calculada a partir dos quadros e da taxa de amostragem |

Os nomes relativos ainda podem revelar espécie, local de coleta ou unidade de pesquisa. Revise-os antes de compartilhar a saída. Veja [referência CLI](docs/cli.md) para códigos de saída e detalhes de ordenação.

## Limites da primeira versão

- Não lê nem converte o payload de áudio.
- Não aceita WAV float, formatos comprimidos, FLAC, RIFX big-endian ou extensões BWF/GUANO.
- Não calcula índices acústicos, identifica espécies ou estima biodiversidade.
- Não remove coordenadas nem declara um conjunto de dados seguro para publicação.

O suporte a WAV é um subconjunto explícito do formato de contêiner, não uma implementação de todos os metadados de áudio de campo. Consulte [formatos e limites](docs/supported-formats.md) antes de depender dele em um fluxo de pesquisa.

## Documentação

- [Guia de uso e CLI](docs/cli.md)
- [Formatos suportados e validações](docs/supported-formats.md)
- [Privacidade e dados de campo](docs/privacy.md)
- [Arquitetura e invariantes](docs/architecture.md)
- [ADR-001: escopo local e sem classificação](docs/decisions/ADR-001-scope.md)
- [Roadmap](ROADMAP.md)
- [Histórico de mudanças](CHANGELOG.md)

## Desenvolvimento

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Fixtures de áudio são construídas em testes; gravações de pesquisa não devem ser adicionadas ao repositório. Consulte [CONTRIBUTING](CONTRIBUTING.md), [AGENTS.md](AGENTS.md) e [SECURITY](SECURITY.md) antes de abrir uma mudança.

## Licença

MIT. Veja [LICENSE](LICENSE).
