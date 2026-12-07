variable "project_id" {
  description = "ID del proyecto de Google Cloud, con la cuenta de facturacion de la prueba gratuita asociada."
  type        = string
}

variable "region" {
  description = "Region de Google Cloud."
  type        = string
  default     = "us-central1"
}

variable "zone" {
  description = "Zona de la VM, dentro de la region."
  type        = string
  default     = "us-central1-a"
}

variable "name_prefix" {
  description = "Prefijo de nombres. Minusculas, numeros y guiones; empieza por letra."
  type        = string
  default     = "l2m"

  validation {
    condition     = can(regex("^[a-z][a-z0-9-]{1,20}$", var.name_prefix))
    error_message = "Entre 2 y 21 caracteres: minusculas, numeros y guiones, empezando por letra."
  }
}

variable "subnet_cidr" {
  description = "CIDR de la subred de la VM."
  type        = string
  default     = "10.30.1.0/24"
}

variable "machine_type" {
  description = "Tipo de maquina amd64. e2-standard-2 tiene 2 vCPU y 8 GB."
  type        = string
  default     = "e2-standard-2"
}

variable "boot_disk_gb" {
  description = "Disco de arranque pd-balanced en GB."
  type        = number
  default     = 40

  validation {
    condition     = var.boot_disk_gb >= 20 && var.boot_disk_gb <= 200
    error_message = "Entre 20 y 200 GB."
  }
}

variable "ssh_user" {
  description = "Usuario Linux de administracion. Unico usuario admitido por sshd."
  type        = string

  validation {
    condition     = can(regex("^[a-z_][a-z0-9_-]{0,31}$", var.ssh_user)) && var.ssh_user != "root"
    error_message = "Nombre de usuario Linux valido y distinto de root."
  }
}

variable "ssh_public_key_path" {
  description = "Ruta de la llave publica SSH del usuario. La privada debe estar junto a ella, sin el sufijo .pub."
  type        = string
  default     = "~/.ssh/id_ed25519.pub"

  validation {
    condition     = endswith(var.ssh_public_key_path, ".pub")
    error_message = "La ruta debe terminar en .pub."
  }
}

variable "repo_url" {
  description = "URL git desde la que la VM clona el repositorio al arrancar."
  type        = string
}

variable "repo_ref" {
  description = "Rama o etiqueta del repositorio."
  type        = string
  default     = "main"
}

variable "migrador_host" {
  description = "Nombre DNS publico que Caddy publicara. Su registro A debe apuntar a la IP estatica."
  type        = string
}

variable "acme_email" {
  description = "Correo para Let's Encrypt."
  type        = string
}

variable "image_version" {
  description = "Etiqueta con la que la VM construye y levanta las imagenes si run_bootstrap es true."
  type        = string
  default     = "latest"
}

variable "app_env" {
  description = "Valor de APP_ENV y L2M_ENVIRONMENT en bootstrap.env: etiqueta deployment.environment de la telemetria."
  type        = string
  default     = "gcp"
}

variable "run_bootstrap" {
  description = "Correr deploy/vm/arrancar-vm.sh al primer arranque: construye en la VM y levanta el Compose con MySQL en contenedor. Con false la VM queda lista para desplegar.sh."
  type        = bool
  default     = false
}

variable "enable_cd" {
  description = "Instalar el despliegue continuo (deploy/vm/cd/instalar.sh) en VMs nuevas. No cambia una VM existente: user-data esta en ignore_changes."
  type        = bool
  default     = false
}
