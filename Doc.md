# 🛡️ Kube LifeLine (kll)

**Kube LifeLine** est l'outil de secours ultime pour les SRE et administrateurs Kubernetes. 
Quand l'Ingress est mort, que le LoadBalancer est aux fraises et que `kubectl` ne répond plus, `kll` ouvre une brèche sécurisée pour reprendre le contrôle.

## ✨ Philosophie
`kll` ne dépend pas de l'état de votre cluster. Il utilise des chemins de traverse (SSH, API Hyperviseur, Cloud API) pour :
1. **S'infiltrer** : Établir un tunnel vers un Master Node.
2. **Exfiltrer** : Récupérer le `admin.conf` (Kubeconfig) directement sur le disque.
3. **Patcher** : Adapter la configuration pour un accès local éphémère.
4. **Immerger** : Lancer un shell prêt à l'emploi avec tous les outils connectés.

## 🚀 Fonctionnalités
- **Multi-Provider** : Supporte SSH, Proxmox (via agent), et bientôt AWS SSM.
- **Failover Intelligent** : Tente plusieurs chemins d'accès jusqu'à trouver une entrée.
- **Auto-Healing Tunnel** : Reconnexion automatique des tunnels en cas de coupure.
- **Ephemeral Shell** : Crée un sous-shell propre qui nettoie tout à la fermeture.
- **Ingress Proxy** (WIP) : Accédez à vos services internes (ArgoCD, Lens) via le tunnel.

## 🛠️ Installation (Debian/Ubuntu)
Téléchargez le dernier `.deb` depuis les Releases et installez-le :
```bash
sudo dpkg -i kll_amd64.deb
```

## 📖 Usage Rapide

```bash
# Lancer une session de secours
kll start my-cluster

# Voir l'état des tunnels actifs
kll status
```