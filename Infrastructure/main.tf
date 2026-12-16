provider "helm" {
  kubernetes = {
    config_path = var.kubeconfig_path
  }
}

resource "helm_release" "agones" {
  name       = "agones"
  repository = "https://agones.dev/chart/stable"
  chart      = "agones"
  version    = "1.47.0"

  namespace        = "agones-system"
  create_namespace = true

  timeout = 600
  wait    = true
}

resource "helm_release" "open_match" {
  name       = "open-match"
  repository = "https://open-match.dev/chart/stable"
  chart      = "open-match"
  version    = "1.8.1"

  namespace        = "open-match"
  create_namespace = true

  timeout = 600
  wait    = true
}

resource "helm_release" "cert_manager" {
  name             = "cert-manager"
  repository       = "https://charts.jetstack.io"
  chart            = "cert-manager"
  version          = "v1.19.0"
  namespace        = "cert-manager"
  create_namespace = true
  wait             = true
  timeout          = 600

  set = [
    {
      name  = "crds.enabled"
      value = "true"
    }
  ]
}
