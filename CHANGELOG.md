# Changelog

Mudanças relevantes para usuários são registradas aqui por versão.

## Unreleased

- Reformulado como pré-voo de arquivos ecoacústicos para detectar falhas antes da análise.
- Adicionados comandos de auditoria para arquivo, diretório e listas UTF-8/`stdin`, com texto e JSONL.
- Detectados arquivos vazios, WAVs inválidos e quadros PCM constantes (aviso conservador).
- Mantida inspeção de metadados em `inspect`; `scan` continua como alias JSONL legado.
- Validação de limites de chunk, profundidade PCM, taxa de bytes e alinhamento.
- Documentação inicial de formato, CLI, arquitetura, privacidade e limites.
