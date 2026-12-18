<p align="center"><img src="assets/logo-horizontal.png" alt="Ecoa" width="240"></p>

<p align="center"><strong>Encontre gravações quebradas antes de gastar horas analisando.</strong></p>

Ecoa é um pré-voo local para equipes de pesquisa ecoacústica. Ele percorre gravações WAV PCM e sinaliza arquivos vazios, inválidos ou com quadros PCM idênticos — problemas que podem passar despercebidos até a etapa de análise. A saída pode alimentar CI e scripts de ingestão.

Ecoa não classifica espécies, estima biodiversidade nem tenta reparar ou apagar arquivos. Uma gravação constante pode ser silêncio legítimo; o sinal é um aviso para revisão, não um diagnóstico de falha.

## Em 30 segundos

Requer Rust 1.75+.

```sh
cargo install --path .
ecoa audit ./recordings --format jsonl
```

Para um inventário de arquivos escolhidos explicitamente, inclusive por `stdin`:

```sh
ecoa audit --file-list recordings.txt --format jsonl
find ./recordings -name '*.wav' | ecoa audit --file-list - --format jsonl
```

A lista usa um caminho por linha; linhas vazias e comentários iniciados por `#` são ignorados. Caminhos são resolvidos a partir do diretório atual. Ecoa não segue links simbólicos ao percorrer uma pasta.

## O que é verificado

- Estrutura e limites do RIFF/WAVE, chunks `fmt ` e `data`, alinhamento e tamanho declarado.
- WAV PCM inteiro de 8, 16, 24 ou 32 bits, com um único chunk de formato e de áudio.
- Arquivo sem quadros completos de áudio.
- Sequência de quadros PCM byte a byte constante, reportada como aviso.
- Uma linha JSONL por arquivo processado, incluindo achados e erros reproduzíveis.

Ecoa lê o payload PCM em blocos de tamanho limitado para checar quadros; não decodifica a forma de onda nem guarda o áudio na memória. Nada é enviado pela rede, alterado ou apagado.

## CI

```sh
ecoa audit ./recordings --format jsonl
```

Saída padrão é texto. Use `--format jsonl` para automação. Erros retornam código `1`; avisos não falham por padrão. Para tratar gravações constantes como falha do gate, acrescente `--fail-on-warning`:

```sh
ecoa audit ./recordings --format jsonl --fail-on-warning
```

`0` significa que não houve erro bloqueante, `1` indica arquivo problemático ou aviso com falha configurada, e `2` indica uso inválido ou erro fatal ao abrir a entrada. JSONL contém `file`, `status`, parâmetros de áudio quando disponíveis, `code` e `message` para achados. Nomes de arquivo podem conter local ou campanha; revise antes de publicar artefatos de CI.

## Limites conhecidos

O primeiro corte aceita somente RIFF/WAVE PCM inteiro little-endian. Não aceita WAV float, WAVE_FORMAT_EXTENSIBLE, codecs comprimidos, RIFX, RF64, BWF, iXML ou GUANO. Ecoa não interpreta duração mínima adequada, clipping, saturação de microfone, calibração, relógio, taxa de amostragem esperada nem condições de campo. Uma forma de onda constante é um indício de revisão, não prova de gravação defeituosa.

Esta ferramenta cobre uma lacuna de pré-voo observada em fluxos ecoacústicos: detectar gravações vazias ou sem dados úteis antes de consumir tempo de processamento. A motivação veio de pedidos públicos no [EMU para detectar arquivos vazios](https://github.com/QutEcoacoustics/emu/issues/425) e aceitar listas de arquivos por `stdin` ([issue #424](https://github.com/QutEcoacoustics/emu/issues/424)). São sinais de oportunidade, não prova de demanda; a hipótese ainda deve ser validada com profissionais de campo.

## Documentação

- [CLI, formatos de saída e códigos de saída](docs/cli.md)
- [Formatos e verificações exatas](docs/supported-formats.md)
- [Privacidade e dados de campo](docs/privacy.md)
- [Arquitetura e limites de memória](docs/architecture.md)
- [Glossário](docs/glossary.md)
- [ADR-001: escopo local e sem classificação](docs/decisions/ADR-001-scope.md)
- [Roadmap](ROADMAP.md) · [Changelog](CHANGELOG.md) · [Contribuição](CONTRIBUTING.md)

## Desenvolvimento

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Os testes constroem arquivos WAV em código dentro de `tests/` ou módulos `#[cfg(test)]`. Não adicione gravações de pesquisa ao repositório. Consulte [AGENTS.md](AGENTS.md) e [SECURITY.md](SECURITY.md).

## Licença

MIT. Veja [LICENSE](LICENSE).
