variable "region" {
  description = "Region de OCI. El cupo Always Free de A1 y MySQL se reclama en la region de origen de la cuenta."
  type        = string
  default     = "us-phoenix-1"
}

variable "config_file_profile" {
  description = "Perfil de ~/.oci/config con el que se autentica el provider."
  type        = string
  default     = "DEFAULT"
}

variable "tenancy_ocid" {
  description = "OCID del tenancy. Se usa solo para el grupo dinamico de la VM."
  type        = string
}

variable "compartment_ocid" {
  description = "OCID del compartment donde se crean los recursos."
  type        = string
}

variable "name_prefix" {
  description = "Prefijo para nombres y etiquetas DNS."
  type        = string
  default     = "migrador"
}

variable "availability_domain_index" {
  description = "Indice del dominio de disponibilidad. Si A1 no tiene capacidad en uno, probar otro."
  type        = number
  default     = 0
}

variable "mysql_availability_domain_index" {
  description = "Indice del dominio de disponibilidad de HeatWave. El cupo Always Free de MySQL.Free puede estar en un dominio distinto al de la VM; null usa el mismo de la VM."
  type        = number
  default     = null
}

variable "vcn_cidr" {
  description = "CIDR de la VCN."
  type        = string
  default     = "10.20.0.0/16"
}

variable "public_subnet_cidr" {
  description = "CIDR de la subred publica (VM con Caddy: solo 80 y 443)."
  type        = string
  default     = "10.20.1.0/24"
}

variable "private_subnet_cidr" {
  description = "CIDR de la subred privada (HeatWave y punto de enlace del Bastion)."
  type        = string
  default     = "10.20.2.0/24"
}

variable "ocpus" {
  description = "OCPU de la VM A1.Flex. El cupo gratuito es 2."
  type        = number
  default     = 2

  validation {
    condition     = var.ocpus >= 1 && var.ocpus <= 2
    error_message = "El cupo Always Free de A1 es de 2 OCPU."
  }
}

variable "memory_in_gbs" {
  description = "RAM en GB de la VM A1.Flex. El cupo gratuito es 12."
  type        = number
  default     = 12

  validation {
    condition     = var.memory_in_gbs >= 6 && var.memory_in_gbs <= 12
    error_message = "El cupo Always Free de A1 es de 12 GB."
  }
}

variable "boot_volume_size_in_gbs" {
  description = "Disco de arranque en GB. El cupo gratuito de block storage es de 200 GB en total."
  type        = number
  default     = 100

  validation {
    condition     = var.boot_volume_size_in_gbs >= 50 && var.boot_volume_size_in_gbs <= 200
    error_message = "Entre 50 y 200 GB."
  }
}

variable "ssh_public_key" {
  description = "Llave publica SSH del usuario opc. Se usa tambien en las sesiones del Bastion."
  type        = string
}

variable "bastion_client_cidr_allow_list" {
  description = "CIDR desde los que se pueden crear sesiones del Bastion, por ejemplo la IP publica del administrador con /32."
  type        = list(string)
}

variable "bastion_max_session_ttl_in_seconds" {
  description = "Duracion maxima de una sesion del Bastion (maximo 10800)."
  type        = number
  default     = 10800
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
  description = "Nombre DNS publico que Caddy publicara. Su registro A debe apuntar a la IP reservada."
  type        = string
}

variable "acme_email" {
  description = "Correo para Let's Encrypt."
  type        = string
}

variable "use_heatwave" {
  description = "Crear MySQL HeatWave Always Free y usarlo en lugar del MySQL en contenedor."
  type        = bool
  default     = true
}

variable "mysql_admin_username" {
  description = "Usuario administrador de HeatWave."
  type        = string
  default     = "admin"
}

variable "mysql_admin_password" {
  description = "Clave del administrador de HeatWave: 8 a 32 caracteres con mayuscula, minuscula, numero y especial."
  type        = string
  sensitive   = true
  default     = null
}

variable "mysql_data_storage_in_gbs" {
  description = "Almacenamiento de datos de HeatWave. El cupo gratuito es 50 GB."
  type        = number
  default     = 50

  validation {
    condition     = var.mysql_data_storage_in_gbs == 50
    error_message = "El cupo Always Free de HeatWave es de 50 GB."
  }
}

variable "bucket_name" {
  description = "Nombre del bucket de Object Storage para respaldos y zips."
  type        = string
  default     = "migrador-backups"
}

variable "backups_retention_in_days" {
  description = "Dias antes de borrar objetos bajo backups/."
  type        = number
  default     = 30
}

variable "zips_retention_in_days" {
  description = "Dias antes de borrar objetos bajo zips/."
  type        = number
  default     = 7
}

variable "image_version" {
  description = "Etiqueta con la que la VM construye y levanta las imagenes."
  type        = string
  default     = "latest"
}
