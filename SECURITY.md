# Security Policy

## Supported Versions

We release patches for security vulnerabilities. Currently supported versions:

| Version | Supported          |
| ------- | ------------------ |
| 1.0.x   | :white_check_mark: |
| < 1.0   | :x:                |

## Reporting a Vulnerability

We take the security of TurboTrack Engine seriously. If you believe you have found a security vulnerability, please report it to us as described below.

### Please do NOT:

- Open a public GitHub issue for security vulnerabilities
- Disclose the vulnerability publicly before it has been addressed

### Please DO:

1. **Email** your findings to: isepehrmohseni@gmail.com
2. **Include** the following details:
   - Type of vulnerability
   - Full paths of source file(s) related to the vulnerability
   - Location of the affected source code (tag/branch/commit or direct URL)
   - Step-by-step instructions to reproduce the issue
   - Proof-of-concept or exploit code (if available)
   - Impact of the vulnerability
   - Suggested fix (if available)

### What to expect:

- **Acknowledgment**: We will acknowledge receipt of your vulnerability report within 48 hours
- **Communication**: We will keep you informed about the progress towards a fix
- **Resolution**: We aim to address critical security issues within 7 days
- **Credit**: We will credit you in the security advisory (unless you prefer to remain anonymous)

## Security Best Practices

When using TurboTrack Engine:

1. **Environment Variables**: Always use environment variables for sensitive data (database credentials, API keys)
2. **Network Security**: Deploy APIs behind proper authentication and HTTPS in production
3. **Input Validation**: Validate all input data, especially when accepting JSON from external sources
4. **Database Access**: Use least-privilege database accounts
5. **Docker Security**:
   - Change default passwords in `docker-compose.yml`
   - Use secrets management in production
   - Keep Docker images updated
6. **Dependencies**: Regularly update dependencies to get security patches

## Known Security Considerations

### Input Validation

- The engine accepts JSON input that may contain large arrays
- Extremely large inputs may consume significant memory
- Consider implementing input size limits in your application

### Database Connections

- Default Docker setup uses basic authentication
- Production deployments should use:
  - Strong passwords
  - TLS/SSL for database connections
  - Network isolation
  - Regular backups

### API Endpoints

- REST and gRPC endpoints are unauthenticated by default
- Implement authentication/authorization in your deployment
- Use rate limiting to prevent abuse
- Deploy behind a reverse proxy with security features

## Security Updates

Security updates will be released as patch versions and announced via:

- GitHub Security Advisories
- Release notes
- CHANGELOG.md

## Disclosure Policy

When we receive a security bug report, we will:

1. Confirm the problem and determine affected versions
2. Audit code to find any similar problems
3. Prepare fixes for all supported versions
4. Release patches as soon as possible
5. Publish a security advisory

## Comments on This Policy

If you have suggestions on how this process could be improved, please submit a pull request or open an issue.

Thank you for helping keep TurboTrack Engine and its users safe!
