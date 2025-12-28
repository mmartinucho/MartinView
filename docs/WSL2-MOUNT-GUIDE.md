# 🔧 Configurando Acesso ao Disco D:\ no WSL2

## Problema

O WSL2 não está montando automaticamente o disco D:\ em `/mnt/d/`.

## Solução

### Opção 1: Montar Manualmente (Temporário)

```bash
# Criar diretório de montagem se não existir
sudo mkdir -p /mnt/d

# Montar o disco D:
sudo mount -t drvfs D: /mnt/d

# Verificar
ls -la /mnt/d/MartinView
```

**Desvantagem:** Precisa fazer isso toda vez que reiniciar o WSL2.

---

### Opção 2: Configurar Auto-mount (Recomendado)

#### 1. Criar/Editar arquivo de configuração do WSL

```bash
sudo nano /etc/wsl.conf
```

#### 2. Adicionar configuração:

```ini
[automount]
enabled = true
root = /mnt/
options = "metadata,umask=22,fmask=11"
mountFsTab = true

[network]
generateHosts = true
generateResolvConf = true
```

#### 3. Reiniciar WSL2

No PowerShell do Windows (como administrador):

```powershell
wsl --shutdown
```

Depois abra o WSL2 novamente e verifique:

```bash
ls -la /mnt/d/MartinView
```

---

### Opção 3: Usando /etc/fstab (Mais Controle)

#### 1. Editar fstab

```bash
sudo nano /etc/fstab
```

#### 2. Adicionar linha:

```
D: /mnt/d drvfs defaults,uid=1000,gid=1000,umask=022,fmask=011 0 0
```

**Importante:** Substitua `1000` pelo seu UID/GID:
```bash
id -u  # seu UID
id -g  # seu GID
```

#### 3. Montar tudo do fstab:

```bash
sudo mount -a
```

#### 4. Verificar:

```bash
ls -la /mnt/d/MartinView
```

---

## Verificação Completa

Após configurar, teste:

```bash
# 1. Listar discos montados
df -h | grep mnt

# 2. Verificar acesso ao MartinView
ls -la /mnt/d/MartinView

# 3. Verificar permissões
stat /mnt/d/MartinView

# 4. Testar leitura de arquivo
ls -la /mnt/d/MartinView/Movies/  # se tiver subpasta
```

---

## Troubleshooting

### Erro: "Permission denied"

```bash
# Verificar permissões
ls -ld /mnt/d/MartinView

# Se necessário, ajustar (cuidado!)
sudo chmod -R 755 /mnt/d/MartinView
```

### Disco não aparece em /mnt/

1. Verificar se está montado no Windows
2. Abrir Explorador de Arquivos e acessar D:\
3. Reiniciar WSL2:
   ```powershell
   # No PowerShell
   wsl --shutdown
   ```

### WSL não inicia após editar /etc/wsl.conf

Se houver erro de sintaxe:

1. Boot em modo de recuperação ou use outro terminal
2. Corrigir ou remover `/etc/wsl.conf`
3. Ou reinstalar WSL2 (última opção)

---

## Aplicando ao MartinView

Após montar com sucesso:

```bash
cd /home/mike/projetos/martinview

# Copiar config de exemplo
cp config.example.toml config.toml

# Editar se necessário (paths já estão corretos)
nano config.toml

# Testar acesso
ls -la /mnt/d/MartinView
```

O arquivo `config.example.toml` já está configurado para usar `/mnt/d/MartinView`.

---

## Quick Commands

```bash
# Montar manualmente agora
sudo mkdir -p /mnt/d && sudo mount -t drvfs D: /mnt/d

# Verificar
ls /mnt/d/MartinView

# Se funcionou, configurar permanentemente
sudo nano /etc/wsl.conf
# (adicionar configuração acima)

# Reiniciar WSL
# No PowerShell Windows: wsl --shutdown
```
