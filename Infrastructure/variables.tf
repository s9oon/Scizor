variable "kubeconfig_path" {
  description = "kubeconfig used to reach the cluster."
  type        = string
  default     = "~/.kube/config"
}
