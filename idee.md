## 1. La Vision Globale

**Kube LifeLine** est un outil de "Disaster Recovery" (secours) en CLI.

* **Sa mission :** Rétablir un accès `kubectl` fonctionnel vers un cluster dont l'entrée principale (LoadBalancer/Ingress) est HS.
* **Sa méthode :** Utiliser le SSH comme "porte dérobée" pour créer un tunnel vers l'API Server, voler les credentials distants et configurer un environnement local éphémère.

---

## 2. L'Architecture du Produit (Le Workflow)

Le binaire `kll` va suivre ce flux logique à chaque exécution :

1. **Phase de Configuration :** Lecture du fichier `kll.toml` (qui contient les IPs des masters et les sauts de bastions).
2. **Phase de Tunneling :** Établissement d'une connexion SSH (potentiellement multi-hop) et ouverture d'un port local (Local Port Forwarding).
3. **Phase de "Heist" (Le Braquage) :** Connexion SSH temporaire pour lire `/etc/kubernetes/admin.conf` sur le master distant.
4. **Phase de Patching :** Création d'un `kubeconfig` temporaire dans `/tmp` où l'URL du serveur est redirigée vers `localhost:[PORT_TUNNEL]`.
5. **Phase d'Immersion :** Lancement d'un nouveau shell (Zsh/Bash) avec la variable `KUBECONFIG` pointant sur notre fichier temporaire.
6. **Phase de Nettoyage :** À la fermeture du shell, `kll` ferme les tunnels et supprime le fichier temporaire.

---

## 3. L'Architecture du Code (Le "Cœur" Rust)

On va découper le projet en modules pour que ce soit propre. Rust est très strict là-dessus, ce qui nous force à être organisés.

* **`cli/`** : Gestion des commandes (`start`, `status`, `stop`) avec la lib `Clap`.
* **`ssh/`** :
* `client.rs` : Gère l'authentification par clé et la connexion aux bastions.
* `tunnel.rs` : La logique de "port forwarding" (transférer les bytes du port local vers le tunnel SSH).


* **`kube/`** :
* `discovery.rs` : Scripts distants pour trouver la config (k3s vs kubeadm).
* `config_handler.rs` : Manipulation du YAML pour injecter le `insecure-skip-tls-verify` et changer l'IP.


* **`shell/`** : Logique pour spawner un sous-processus terminal proprement.

---

## 4. La Stack Technique (Rappel)

| Composant | Technologie | Pourquoi ? |
| --- | --- | --- |
| **Langage** | **Rust** | Binaire unique, performance, sécurité mémoire. |
| **Async Runtime** | **Tokio** | Indispensable pour gérer le tunnel réseau sans ramer. |
| **Protocole SSH** | **Russh** | Pur Rust, permet de gérer les tunnels de façon granulaire. |
| **Config** | **Serde / Toml** | Standard, facile à éditer pour l'utilisateur. |
| **Packaging** | **Cargo-deb** | Pour sortir un `.deb` pro pour Debian/Ubuntu. |

---

## 5. Roadmap de Développement

* **Phase 1 (Le POC) :** Réussir une connexion SSH simple et lire un fichier distant.
* **Phase 2 (Le Tunnel) :** Faire passer un flux TCP (un simple `curl` sur l'API) à travers le tunnel Rust.
* **Phase 3 (Le Kubeconfig) :** Automatiser la création du fichier de config temporaire.
* **Phase 4 (L'Immersion) :** Spawner le shell avec les variables d'environnement.
* **Phase 5 (Le Multi-hop) :** Gérer les bastions en cascade (le fameux SSH -J).

---

## Prochaine étape concrète : "Le Heist"

Pour que tu puisses voir la puissance de Rust, on va commencer par coder la **Phase 1**.
Le but : Un petit programme qui se connecte en SSH à ta VM Proxmox et affiche le contenu de `/etc/hostname`.

**Est-ce que tu es prêt à ce qu'on écrive ce premier module `ssh/client.rs` ?** (Il faudra que tu aies une IP de VM, un utilisateur, et le chemin de ta clé privée sous le coude).