# Adicionando Mídia Local - MartinView

## 📁 O que é "Plex-style"?

**Plex-style** refere-se à organização de arquivos de mídia seguindo as melhores práticas do Plex Media Server:

### Estrutura Plex-Style para Filmes

```
D:\MartinView\Movies\
├── Avatar (2009)/
│   └── Avatar (2009).mkv
├── Inception (2010)/
│   ├── Inception (2010).mp4
│   └── Inception (2010).srt
├── The Matrix (1999)/
│   └── The Matrix (1999).mkv
└── Interstellar (2014)/
    └── Interstellar (2014).mkv
```

**Formato recomendado:** `Nome do Filme (Ano)/Nome do Filme (Ano).extensão`

### Estrutura Plex-Style para Séries

```
D:\MartinView\Series\
├── Breaking Bad/
│   ├── Season 01/
│   │   ├── Breaking Bad - S01E01 - Pilot.mkv
│   │   ├── Breaking Bad - S01E02 - Cat's in the Bag.mkv
│   │   └── ...
│   ├── Season 02/
│   │   ├── Breaking Bad - S02E01.mkv
│   │   └── ...
│   └── ...
├── Game of Thrones/
│   ├── Season 01/
│   │   ├── Game of Thrones - S01E01.mkv
│   │   └── ...
│   └── ...
```

**Formato recomendado:** `Nome da Série/Season XX/Nome da Série - SxxExx - Título.extensão`

### Por que Plex-style?

✅ **Vantagens:**
- Identificação automática super precisa
- TMDb/IMDb encontram facilmente
- Organizado e fácil de navegar
- Suporte a extras (trailers, behind the scenes)
- Legendas ficam junto com o vídeo

❌ **Alternativas (menos ideais):**
- Tudo solto em uma pasta
- Apenas por nome sem ano
- Abreviações confusas

---

## 🗂️ Sua Configuração Atual

Com base nas suas pastas:

```
D:\MartinView\     # Pasta principal de mídia
Z:\                # Disco adicional
```

### Organização Recomendada

```
D:\MartinView\
├── Movies\
│   ├── Avatar (2009)\
│   ├── Inception (2010)\
│   └── ...
├── Series\
│   ├── Breaking Bad\
│   ├── Stranger Things\
│   └── ...
├── Documentaries\
│   └── ...
└── Extras\
    └── Trailers\

Z:\
├── Movies-4K\      # Filmes em 4K se tiver
├── Concerts\
└── Anime\
```

---

## ⚙️ Configuração do MartinView

### Windows (Ambiente Nativo)

Se você vai rodar o MartinView direto no Windows:

**`config.toml`:**
```toml
[server]
host = "127.0.0.1"
port = 8080

[media]
paths = [
    "D:\\MartinView\\Movies",
    "D:\\MartinView\\Series",
    "D:\\MartinView\\Documentaries",
    "Z:\\Movies-4K",
    "Z:\\Anime"
]

# Extensões de vídeo suportadas
video_extensions = ["mkv", "mp4", "avi", "mov", "wmv", "flv", "webm", "m4v"]

# Ignorar arquivos
ignore_patterns = [
    "*.nfo",
    "*.jpg", 
    "*.png",
    "*.txt",
    "*sample*",
    "*trailer*"
]

[tmdb]
api_key = "YOUR_TMDB_API_KEY"
language = "pt-BR"

[scanning]
auto_scan_on_start = true
rescan_interval = 24  # horas
```

### WSL2 (Windows Subsystem for Linux)

Se você está usando WSL2:

```toml
[media]
# No WSL2, discos Windows ficam em /mnt/
# D:\MartinView é acessível como /mnt/d/MartinView
paths = [
    "/mnt/d/MartinView"
]

# Se tiver subpastas organizadas:
# paths = [
#     "/mnt/d/MartinView/Movies",
#     "/mnt/d/MartinView/Series",
# ]
```

**Verificar acesso:**
```bash
ls -la /mnt/d/MartinView
```

### Docker no Windows

**`docker-compose.yml`:**
```yaml
version: '3.8'

services:
  martinview:
    image: martinview/martinview:latest
    container_name: martinview
    ports:
      - "8080:8080"
    volumes:
      # Dados da aplicação
      - ./martinview-data:/app/data
      
      # Mídia (Windows paths - importante usar // no início)
      - D:/MartinView/Movies:/media/movies:ro
      - D:/MartinView/Series:/media/series:ro
      - Z:/:/media/disk-z:ro
    environment:
      - TMDB_API_KEY=your_api_key_here
      - RUST_LOG=info
      # Paths dentro do container
      - MEDIA_PATHS=/media/movies,/media/series,/media/disk-z
    restart: unless-stopped
```

---

## 🔍 Scanner de Mídia

### Como o Scanner Funciona

1. **Scan Inicial:** Na primeira execução, varre todas as pastas configuradas
2. **Detecção de Arquivos:** Identifica arquivos de vídeo pelas extensões
3. **Parse de Nomes:** Extrai título, ano, temporada/episódio
4. **Busca de Metadata:** Consulta TMDb para informações completas
5. **Cache:** Salva tudo no banco de dados local

### Padrões de Nome Suportados

#### Filmes
```
✅ Avatar (2009).mkv
✅ Avatar.2009.1080p.BluRay.mkv
✅ Avatar.2009.mkv
✅ Avatar[2009].mkv
❌ Avatar.mkv  (sem ano, pode confundir)
❌ movie1.mkv  (impossível identificar)
```

#### Séries
```
✅ Breaking Bad - S01E01.mkv
✅ Breaking.Bad.S01E01.mkv
✅ Breaking Bad - 1x01.mkv
✅ Breaking Bad S01E01 - Pilot.mkv
❌ BB 101.mkv  (muito ambíguo)
```

### Scan Manual

```bash
# Via CLI
martinview-cli scan --path "D:\MartinView"

# Forçar re-scan completo
martinview-cli scan --force

# Scan de uma pasta específica
martinview-cli scan --path "D:\MartinView\Movies" --type movie

# Ver progresso
martinview-cli scan --status
```

### Scan Automático

Configurado em `config.toml`:

```toml
[scanning]
# Auto-scan ao iniciar
auto_scan_on_start = true

# Re-scan periódico (em horas)
rescan_interval = 24  # Uma vez por dia

# Scan incremental (apenas novos arquivos)
incremental = true

# Notificar quando concluir
notify_on_complete = true
```

---

## 📝 Renomeando Arquivos em Massa

Se seus arquivos não estão no padrão Plex-style, você pode usar ferramentas:

### Filebot (Recomendado)

Windows tool que renomeia automaticamente seguindo padrões:

```bash
# Download: https://www.filebot.net/

# Exemplo de uso
filebot -rename "D:\MartinView\Movies" --db TheMovieDB --format "{n} ({y})/{n} ({y})"
```

### PowerShell Script

```powershell
# Exemplo simples para filmes
Get-ChildItem "D:\MartinView\Movies" -Filter *.mkv | ForEach-Object {
    $name = $_.BaseName
    # Adiciona ano se não tiver
    if ($name -notmatch '\(\d{4}\)') {
        # Você teria que identificar o ano manualmente ou via API
        Write-Host "Arquivo sem ano: $name"
    }
}
```

### Renamer (GUI)

- [Bulk Rename Utility](https://www.bulkrenameutility.co.uk/)
- [Advanced Renamer](https://www.advancedrenamer.com/)

---

## 🎯 Organização Ideal para MartinView

### Estrutura Recomendada

```
D:\MartinView\
├── 📁 Movies\
│   ├── 📁 Action\
│   │   ├── 📁 Avatar (2009)\
│   │   └── 📁 The Matrix (1999)\
│   ├── 📁 Drama\
│   └── 📁 Comedy\
├── 📁 Series\
│   ├── 📁 Breaking Bad\
│   └── 📁 Stranger Things\
├── 📁 Documentaries\
├── 📁 Kids\
└── 📁 Anime\

Z:\
├── 📁 Movies-4K\
└── 📁 Backup\
```

### Metadados Adicionais (Opcional)

Você pode adicionar arquivos extras junto com os vídeos:

```
Avatar (2009)/
├── Avatar (2009).mkv          # Vídeo principal
├── Avatar (2009).pt-BR.srt    # Legenda PT-BR
├── Avatar (2009).en.srt       # Legenda EN
├── poster.jpg                 # Poster customizado
├── backdrop.jpg               # Backdrop customizado
├── movie.nfo                  # Metadata XML (Kodi format)
└── extras/
    ├── trailer.mp4
    └── behind-the-scenes.mp4
```

MartinView detectará e usará esses arquivos quando disponíveis.

---

## 🔄 Atualizando a Biblioteca

### Quando Re-scanear?

- ✅ Após adicionar novos filmes/séries
- ✅ Após renomear arquivos
- ✅ Se metadata estiver errado
- ✅ Periodicamente (configurado) para pegar novos arquivos

### Como Re-scanear

**Via Web UI:**
1. Vá em Settings → Library
2. Clique em "Scan Media"
3. Aguarde a conclusão

**Via CLI:**
```bash
martinview-cli rescan
```

**Via API:**
```bash
curl -X POST http://localhost:8080/api/scan
```

---

## 🐛 Troubleshooting

### Arquivos não aparecem

**Checklist:**
1. ✅ Arquivo tem extensão suportada? (.mkv, .mp4, etc.)
2. ✅ Path está configurado em `config.toml`?
3. ✅ Permissões de leitura estão OK?
4. ✅ Nome do arquivo segue um padrão identificável?
5. ✅ Scan foi executado?

```bash
# Ver logs do scanner
RUST_LOG=martinview::scanner=debug martinview
```

### Metadata incorreto

1. **Renomear arquivo** para ser mais específico (adicionar ano)
2. **Forçar refresh:**
   ```bash
   martinview-cli refresh-metadata --id "tt0111161"
   ```
3. **Editar manualmente** via Web UI (Settings → Edit Metadata)

### Performance lenta no scan

Se você tem muitos arquivos (>10.000):

```toml
[scanning]
# Scan em paralelo
parallel_workers = 4

# Cache mais agressivo
cache_metadata = true
cache_duration = 2592000  # 30 dias

# Ignorar pastas grandes de samples
ignore_patterns = ["**/Samples/**", "**/Extras/**"]
```

---

## 💡 Dicas

1. **Use SSD para o banco de dados** - Muito mais rápido
2. **Organize antes de adicionar** - Menos re-scans necessários
3. **Mantenha padrão consistente** - Facilita manutenção
4. **Backup dos metadados** - `martinview-data/` tem tudo
5. **Use RAID para mídia** - Proteção contra perda de dados

---

**Próximo:** [Instalando Addons](addons.md)
