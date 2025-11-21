# Rust RDS CRUD Application with Terraform

Rust로 구현한 PostgreSQL RDS CRUD 애플리케이션과 AWS 인프라를 Terraform으로 관리하는 프로젝트입니다.

## 프로젝트 구조

```
.
├── src/
│   └── main.rs           # Rust CRUD 애플리케이션
├── terraform/            # Terraform 인프라 코드
│   ├── main.tf          # 메인 설정
│   ├── variables.tf     # 변수 정의
│   ├── vpc.tf           # VPC 및 네트워크 설정
│   ├── security_groups.tf # 보안 그룹
│   ├── rds.tf           # RDS PostgreSQL 인스턴스
│   ├── ec2.tf           # EC2 인스턴스
│   ├── user_data.sh     # EC2 초기화 스크립트
│   ├── outputs.tf       # 출력 값
│   └── terraform.tfvars.example  # 변수 예제
├── Cargo.toml           # Rust 의존성
└── .env.example         # 환경 변수 예제
```

## 기능

### CRUD 작업
- **CREATE**: 새로운 사용자 생성
- **READ**: 사용자 조회 (단건/전체)
- **UPDATE**: 사용자 정보 수정
- **DELETE**: 사용자 삭제

### AWS 인프라
- **VPC**: 격리된 네트워크 환경
- **Public Subnet**: EC2 인스턴스용
- **Private Subnet**: RDS 인스턴스용
- **RDS PostgreSQL**: 관리형 데이터베이스
- **EC2**: 애플리케이션 실행 환경
- **Security Groups**: 네트워크 보안

## 사전 요구사항

- Rust (1.70+)
- Terraform (1.0+)
- AWS CLI 및 인증 설정
- AWS 계정 및 권한

## 로컬 개발 환경 설정

### 1. 의존성 설치

```bash
cargo build
```

### 2. PostgreSQL 로컬 설정 (Docker)

```bash
docker run --name postgres \
  -e POSTGRES_PASSWORD=postgres \
  -e POSTGRES_DB=rdsdb \
  -p 5432:5432 \
  -d postgres:15
```

### 3. 환경 변수 설정

```bash
cp .env.example .env
# .env 파일을 편집하여 DATABASE_URL 설정
```

### 4. 애플리케이션 실행

```bash
cargo run
```

## Terraform으로 AWS 인프라 배포

### 1. Terraform 변수 설정

```bash
cd terraform
cp terraform.tfvars.example terraform.tfvars
# terraform.tfvars 파일을 편집하여 변수 설정
```

**중요**: `db_password`는 강력한 비밀번호로 설정하세요.

### 2. Terraform 초기화

```bash
terraform init
```

### 3. 인프라 계획 확인

```bash
terraform plan
```

### 4. 인프라 배포

```bash
terraform apply
```

배포가 완료되면 다음 정보가 출력됩니다:
- RDS 엔드포인트
- EC2 공개 IP
- SSH 연결 명령어

### 5. EC2 인스턴스에 접속

```bash
ssh -i your-key.pem ec2-user@<EC2_PUBLIC_IP>
```

### 6. EC2에서 애플리케이션 실행

```bash
# 프로젝트 클론
cd /opt/rds-crud-app
git clone <YOUR_REPO_URL> .

# 빌드 및 실행
cargo build --release
./target/release/rds-crud-app
```

## 인프라 삭제

```bash
cd terraform
terraform destroy
```

## 환경 변수

| 변수 | 설명 | 기본값 |
|------|------|--------|
| DATABASE_URL | PostgreSQL 연결 URL | - |

## Terraform 변수

| 변수 | 설명 | 기본값 |
|------|------|--------|
| aws_region | AWS 리전 | ap-northeast-2 |
| project_name | 프로젝트 이름 | rds-crud-app |
| db_name | 데이터베이스 이름 | rdsdb |
| db_username | DB 사용자명 | dbadmin |
| db_password | DB 비밀번호 | - (필수) |
| db_instance_class | RDS 인스턴스 타입 | db.t3.micro |
| ec2_instance_type | EC2 인스턴스 타입 | t3.micro |
| ec2_key_name | EC2 키 페어 이름 | "" (선택) |

## 비용 고려사항

이 프로젝트는 다음 AWS 리소스를 사용합니다:
- RDS PostgreSQL (db.t3.micro) - 시간당 과금
- EC2 인스턴스 (t3.micro) - 시간당 과금
- EBS 스토리지
- 데이터 전송

**중요**: 사용하지 않을 때는 `terraform destroy`로 리소스를 삭제하세요.

## 보안 고려사항

1. **비밀번호**: 강력한 데이터베이스 비밀번호 사용
2. **SSH 키**: EC2 접근을 위한 SSH 키 페어 생성
3. **보안 그룹**: RDS는 EC2에서만 접근 가능하도록 설정됨
4. **암호화**: RDS 스토리지 암호화 활성화됨
5. **백업**: 7일간 자동 백업 활성화됨

## 라이선스

MIT License
