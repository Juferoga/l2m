variable "project_id" {
  description = "ID del proyecto de Google Cloud con facturacion activa."
  type        = string
}

variable "region" {
  description = "Region de todos los recursos regionales."
  type        = string
  default     = "us-central1"
}

variable "name_prefix" {
  description = "Prefijo de nombres. Minusculas, numeros y guiones; empieza por letra."
  type        = string
  default     = "l2m"

  validation {
    condition     = can(regex("^[a-z][a-z0-9-]{1,14}$", var.name_prefix))
    error_message = "Entre 2 y 15 caracteres: minusculas, numeros y guiones, empezando por letra."
  }
}

variable "environment" {
  description = "Valor de APP_ENV y de deployment.environment en la telemetria."
  type        = string
  default     = "gcp-gestionado"
}

variable "domain" {
  description = "Nombre DNS publico. Su registro A debe apuntar a la salida lb_ip."
  type        = string
}

variable "subnet_cidr" {
  description = "CIDR de la subred donde Cloud Run (Direct VPC egress) toma sus IP. Un /26 admite unas 60 instancias."
  type        = string
  default     = "10.40.0.0/26"
}

variable "image_tag" {
  description = "Etiqueta de las imagenes api, front y edge en Artifact Registry. El repositorio es inmutable, asi que latest se rechaza."
  type        = string
  nullable    = false

  validation {
    condition     = length(trimspace(var.image_tag)) > 0 && var.image_tag != "latest"
    error_message = "image_tag es obligatoria y no puede ser latest: el repositorio de Artifact Registry es inmutable."
  }
}

variable "worker_image_tag" {
  description = "Etiqueta de la imagen del worker. Si es null usa image_tag."
  type        = string
  default     = null
}

variable "oauth2_proxy_tag" {
  description = "Etiqueta de oauth2-proxy copiada a Artifact Registry."
  type        = string
  default     = "v7.15.6"
}

variable "alloy_tag" {
  description = "Etiqueta de Grafana Alloy copiada a Artifact Registry."
  type        = string
  default     = "v1.22.0"
}

variable "google_oauth_client_id" {
  description = "Client ID del cliente OAuth de Google que usa oauth2-proxy."
  type        = string
}

variable "google_oauth_client_secret" {
  description = "Client secret del cliente OAuth de Google."
  type        = string
  sensitive   = true
}

variable "admin_emails" {
  description = "Correos con rol admin, separados por comas."
  type        = string
}

variable "mailtrap_api_token" {
  description = "Token de la API HTTPS de Mailtrap. Vacio apaga los correos."
  type        = string
  default     = ""
  sensitive   = true
}

variable "grafana_otlp_endpoint" {
  description = "Endpoint OTLP de Grafana Cloud, termina en /otlp."
  type        = string
}

variable "grafana_instance_id" {
  description = "Usuario (instance id) de Grafana Cloud."
  type        = string
}

variable "grafana_otlp_token" {
  description = "Token glc_ de una access policy de Grafana Cloud."
  type        = string
  sensitive   = true
}

variable "app_min_instances" {
  description = "Instancias minimas del servicio app. El API corre hilos propios (outbox, correos, purga), asi que nunca baja de 1."
  type        = number
  default     = 2

  validation {
    condition     = var.app_min_instances >= 1
    error_message = "Al menos 1 instancia."
  }
}

variable "app_max_instances" {
  description = "Instancias maximas del servicio app."
  type        = number
  default     = 10
}

variable "worker_instances" {
  description = "Instancias del pool del worker. Valkey reparte los mensajes entre ellas; el escalado es manual."
  type        = number
  default     = 2

  validation {
    condition     = var.worker_instances >= 1
    error_message = "Al menos 1 instancia: nadie mas consume la cola."
  }
}

variable "worker_concurrency" {
  description = "WORKER_CONCURRENCY: trabajos simultaneos por instancia."
  type        = number
  default     = 2
}

variable "db_tier" {
  description = "Tipo de maquina de Cloud SQL."
  type        = string
  default     = "db-custom-1-3840"
}

variable "db_high_availability" {
  description = "REGIONAL crea una instancia en espera en otra zona; ZONAL no."
  type        = bool
  default     = true
}

variable "db_disk_gb" {
  description = "Disco SSD inicial en GB. Crece solo."
  type        = number
  default     = 10
}

variable "db_backup_retained_days" {
  description = "Dias de respaldos automaticos y de registros binarios para PITR."
  type        = number
  default     = 7

  validation {
    condition     = var.db_backup_retained_days >= 1 && var.db_backup_retained_days <= 35
    error_message = "Entre 1 y 35 dias."
  }
}

variable "db_deletion_protection" {
  description = "Impide borrar la instancia de Cloud SQL con terraform destroy."
  type        = bool
  default     = true
}

variable "valkey_node_type" {
  description = "Tipo de nodo de Memorystore for Valkey."
  type        = string
  default     = "CUSTOM_PICO"
}

variable "valkey_replica_count" {
  description = "Replicas por shard. Con 1, una caida del primario no pierde la cola."
  type        = number
  default     = 1
}

variable "armor_rate_limit_count" {
  description = "Peticiones POST /api/migrations por IP en el intervalo de armor_rate_limit_interval_sec."
  type        = number
  default     = 300
}

variable "armor_rate_limit_interval_sec" {
  description = "Intervalo del limite de Cloud Armor, en segundos."
  type        = number
  default     = 300
}

variable "alert_email" {
  description = "Correo que recibe las alertas de Cloud Monitoring. Vacio no crea canal ni alertas."
  type        = string
  default     = ""
}

variable "deletion_protection" {
  description = "Proteccion contra borrado de los servicios de Cloud Run."
  type        = bool
  default     = true
}
