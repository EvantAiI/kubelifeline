# 🚀 Kube LifeLine (kll)

**Disaster Recovery CLI tool for Kubernetes clusters**

## What is it?

Kube LifeLine is a tool that restores `kubectl` access to a Kubernetes cluster when the main entry point (LoadBalancer/Ingress) is down.

It uses SSH as a backdoor to:
- Create a tunnel to the API Server
- Retrieve remote credentials
- Configure a temporary local environment
- Spawn a rescue shell with working `kubectl`

## Installation

### From .deb package (Debian/Ubuntu)

```bash
sudo dpkg -i kubelifeline_0.1.0_amd64.deb
```

### From source

```bash
cargo install --path .
```

## Usage

```bash
# Start a rescue session
kll start

# Check tunnel status
kll status

# Stop active tunnel
kll stop
```

## Configuration

Create a `kll.toml` file with your cluster details:

```toml
[cluster]
master_ips = ["192.168.1.10", "192.168.1.11"]

[ssh]
user = "root"
key_path = "~/.ssh/id_rsa"

[bastion]
enabled = false
```

## Development Status

🚧 This project is in active development. Phase 1 (SSH POC) is in progress.

## License

MIT - See LICENSE file for details

