#!/bin/bash

# TurboEngine Management Script

set -e

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

REST_PORT="${REST_PORT:-8090}"
GRPC_PORT="${GRPC_PORT:-50051}"
REST_BINARY="./target/release/turbo-rest"
GRPC_BINARY="./target/release/turbo-grpc"

REST_PID_FILE="/tmp/turbo-rest.pid"
GRPC_PID_FILE="/tmp/turbo-grpc.pid"

LOG_DIR="./logs"
REST_LOG="$LOG_DIR/rest.log"
GRPC_LOG="$LOG_DIR/grpc.log"

print_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

check_port() {
    local port=$1
    if lsof -Pi :$port -sTCP:LISTEN -t >/dev/null 2>&1; then
        return 0
    else
        return 1
    fi
}

kill_port() {
    local port=$1
    local pid=$(lsof -ti:$port 2>/dev/null)
    if [ ! -z "$pid" ]; then
        print_warning "Killing process on port $port (PID: $pid)"
        kill -9 $pid 2>/dev/null || true
        sleep 1
    fi
}

verify_build() {
    echo
    echo -e "${BLUE}============================================${NC}"
    echo -e "${BLUE}  TurboTrack Build Verification${NC}"
    echo -e "${BLUE}============================================${NC}"
    echo

    print_info "[1/4] Cleaning previous build..."
    cargo clean > /dev/null 2>&1
    print_success "Clean complete"
    echo

    print_info "[2/4] Building release binaries..."
    BUILD_LOG=$(mktemp)
    if cargo build --release 2>&1 | tee "$BUILD_LOG" | grep -q "Finished"; then
        print_success "Build successful"
    else
        print_error "Build failed"
        cat "$BUILD_LOG"
        rm "$BUILD_LOG"
        exit 1
    fi
    echo

    print_info "[3/4] Checking for warnings..."
    WARNING_COUNT=$(grep -c "warning" "$BUILD_LOG" 2>/dev/null || echo 0)
    WARNING_COUNT=$(echo "$WARNING_COUNT" | tr -d '\n' | head -1)
    if [ "$WARNING_COUNT" -eq 0 ] 2>/dev/null; then
        print_success "No warnings found"
    else
        print_error "Found $WARNING_COUNT warning(s):"
        grep "warning" "$BUILD_LOG"
        rm "$BUILD_LOG"
        exit 1
    fi
    echo

    print_info "[4/4] Verifying binaries..."
    BINARIES=(
        "target/release/turbo-engine"
        "target/release/turbo-rest"
        "target/release/turbo-grpc"
    )

    ALL_EXIST=true
    for binary in "${BINARIES[@]}"; do
        if [ -f "$binary" ]; then
            SIZE=$(ls -lh "$binary" | awk '{print $5}')
            print_success "$(basename $binary) (${SIZE})"
        else
            print_error "$(basename $binary) - NOT FOUND"
            ALL_EXIST=false
        fi
    done

    rm "$BUILD_LOG"
    echo

    if [ "$ALL_EXIST" = true ]; then
        echo -e "${GREEN}============================================${NC}"
        echo -e "${GREEN}  ✓ All Checks Passed!${NC}"
        echo -e "${GREEN}============================================${NC}"
        echo
        print_info "The project builds cleanly with:"
        echo "  • Zero warnings"
        echo "  • Zero errors"
        echo "  • All binaries present"
        echo
    else
        echo -e "${RED}============================================${NC}"
        echo -e "${RED}  ✗ Verification Failed${NC}"
        echo -e "${RED}============================================${NC}"
        exit 1
    fi
}

build_binaries() {
    if [ -f "$REST_BINARY" ] && [ -f "$GRPC_BINARY" ]; then
        print_info "Release binaries already exist, skipping build"
        return 0
    fi
    
    print_info "Building TurboTrack binaries..."
    
    if ! cargo build --release --bin turbo-rest --bin turbo-grpc; then
        print_error "Build failed!"
        exit 1
    fi
    
    print_success "Binaries built successfully"
}

ensure_binaries() {
    if [ ! -f "$REST_BINARY" ] || [ ! -f "$GRPC_BINARY" ]; then
        print_warning "Release binaries not found, building..."
        build_binaries
    fi
}

start_rest() {
    print_info "Starting REST API server on port $REST_PORT..."
    
    if check_port $REST_PORT; then
        kill_port $REST_PORT
    fi
    
    mkdir -p "$LOG_DIR"
    PORT=$REST_PORT nohup $REST_BINARY > "$REST_LOG" 2>&1 &
    local pid=$!
    echo $pid > "$REST_PID_FILE"
    
    sleep 2
    if ps -p $pid > /dev/null 2>&1; then
        print_success "REST API server started (PID: $pid)"
        print_info "  URL: http://localhost:$REST_PORT"
        print_info "  Logs: $REST_LOG"
        return 0
    else
        print_error "REST server failed to start. Check logs: $REST_LOG"
        return 1
    fi
}

start_grpc() {
    print_info "Starting gRPC server on port $GRPC_PORT..."
    
    if check_port $GRPC_PORT; then
        kill_port $GRPC_PORT
    fi
    
    mkdir -p "$LOG_DIR"
    PORT=$GRPC_PORT nohup $GRPC_BINARY > "$GRPC_LOG" 2>&1 &
    local pid=$!
    echo $pid > "$GRPC_PID_FILE"
    
    sleep 2
    if ps -p $pid > /dev/null 2>&1; then
        print_success "gRPC server started (PID: $pid)"
        print_info "  URL: localhost:$GRPC_PORT"
        print_info "  Logs: $GRPC_LOG"
        return 0
    else
        print_error "gRPC server failed to start. Check logs: $GRPC_LOG"
        return 1
    fi
}

stop_servers() {
    print_info "Stopping servers..."
    
    local stopped=0
    
    if [ -f "$REST_PID_FILE" ]; then
        local pid=$(cat "$REST_PID_FILE")
        if ps -p $pid > /dev/null 2>&1; then
            kill $pid 2>/dev/null && print_success "REST server stopped (PID: $pid)" && stopped=1
        fi
        rm -f "$REST_PID_FILE"
    fi
    
    if [ -f "$GRPC_PID_FILE" ]; then
        local pid=$(cat "$GRPC_PID_FILE")
        if ps -p $pid > /dev/null 2>&1; then
            kill $pid 2>/dev/null && print_success "gRPC server stopped (PID: $pid)" && stopped=1
        fi
        rm -f "$GRPC_PID_FILE"
    fi
    
    kill_port $REST_PORT
    kill_port $GRPC_PORT
    
    if [ $stopped -eq 0 ]; then
        print_warning "No running servers found"
    fi
}

check_status() {
    echo
    print_info "Server Status"
    echo "================================"
    
    local rest_running=false
    local grpc_running=false
    
    if [ -f "$REST_PID_FILE" ]; then
        local pid=$(cat "$REST_PID_FILE")
        if ps -p $pid > /dev/null 2>&1; then
            print_success "REST API: Running (PID: $pid, Port: $REST_PORT)"
            rest_running=true
        else
            print_error "REST API: Not running (stale PID file)"
            rm -f "$REST_PID_FILE"
        fi
    else
        print_error "REST API: Not running"
    fi
    
    if [ -f "$GRPC_PID_FILE" ]; then
        local pid=$(cat "$GRPC_PID_FILE")
        if ps -p $pid > /dev/null 2>&1; then
            print_success "gRPC: Running (PID: $pid, Port: $GRPC_PORT)"
            grpc_running=true
        else
            print_error "gRPC: Not running (stale PID file)"
            rm -f "$GRPC_PID_FILE"
        fi
    else
        print_error "gRPC: Not running"
    fi
    
    echo
    
    if $rest_running && $grpc_running; then
        return 0
    else
        return 1
    fi
}

tail_logs() {
    if [ -f "$REST_LOG" ] && [ -f "$GRPC_LOG" ]; then
        print_info "Tailing logs (Ctrl+C to stop)..."
        tail -f "$REST_LOG" "$GRPC_LOG"
    else
        print_warning "No log files found. Start servers first."
    fi
}

test_servers() {
    print_info "Testing servers..."
    echo
    
    print_info "Testing REST API..."
    if curl -s http://localhost:$REST_PORT/health > /dev/null; then
        print_success "REST API: Responding"
    else
        print_error "REST API: Not responding"
    fi
    
    print_info "Testing gRPC..."
    if command -v grpcurl &> /dev/null; then
        if grpcurl -plaintext localhost:$GRPC_PORT list > /dev/null 2>&1; then
            print_success "gRPC: Responding"
        else
            print_error "gRPC: Not responding"
        fi
    else
        print_warning "grpcurl not installed, skipping gRPC test"
    fi
    echo
}

show_help() {
    cat << EOF

TurboTrack Unified Management Script
====================================

Usage: $0 [COMMAND]

Commands:
    verify          Verify clean build (zero warnings/errors)
    build           Build release binaries only
    start           Start both servers
    stop            Stop both servers
    restart         Stop, rebuild, and start servers
    status          Check if servers are running
    logs            Tail server logs
    test            Test if servers are responding
    preprocess      Preprocess OSM data to CH hierarchy
    routing-bench   Benchmark routing engine performance
    help            Show this help message

Examples:
    $0 verify                           # Verify clean build
    $0 start                            # Start both servers
    $0 restart                          # Rebuild and restart
    $0 status                           # Check server status
    $0 logs                             # View logs
    $0 preprocess iran-latest.osm.pbf   # Preprocess OSM data

Routing Commands:
    $0 preprocess <pbf-file> [output] [profile]
        Preprocess OSM PBF file to CH hierarchy
        Arguments:
            pbf-file    Path to OSM PBF file (required)
            output      Output CH hierarchy file (default: data/iran_ch.bin)
            profile     Speed profile: car or truck (default: car)
        
        Example:
            $0 preprocess data/iran-latest.osm.pbf
            $0 preprocess data/iran-latest.osm.pbf data/custom_ch.bin truck
    
    $0 routing-bench [hierarchy] [queries]
        Benchmark routing performance
        Arguments:
            hierarchy   CH hierarchy file (default: data/iran_ch.bin)
            queries     Number of queries (default: 1000)
        
        Example:
            $0 routing-bench
            $0 routing-bench data/iran_ch.bin 5000

Server Configuration:
    REST API: http://localhost:$REST_PORT
    gRPC API: localhost:$GRPC_PORT
    
    Logs directory: $LOG_DIR
    REST log: $REST_LOG
    gRPC log: $GRPC_LOG

Environment Variables:
    REST_PORT       REST API port (default: 8090)
    GRPC_PORT       gRPC port (default: 50051)

EOF
}

main() {
    local command="${1:-start}"
    
    case "$command" in
        verify)
            verify_build
            ;;
            
        build)
            build_binaries
            ;;
            
        start)
            echo
            print_info "🚀 Starting TurboTrack Servers"
            echo "================================"
            echo
            
            ensure_binaries
            
            start_rest
            rest_status=$?
            
            start_grpc
            grpc_status=$?
            
            echo
            if [ $rest_status -eq 0 ] && [ $grpc_status -eq 0 ]; then
                print_success "✓ All servers started successfully!"
                echo
                print_info "Quick Test Commands:"
                echo "  curl http://localhost:$REST_PORT/health"
                echo "  curl http://localhost:$REST_PORT/api/v1/algorithms"
                echo
                print_info "To stop servers:"
                echo "  $0 stop"
                echo
                print_info "To view logs:"
                echo "  $0 logs"
            else
                print_error "Some servers failed to start. Check logs for details."
                exit 1
            fi
            ;;
            
        stop)
            stop_servers
            ;;
            
        restart)
            print_info "Restarting servers..."
            stop_servers
            sleep 2
            print_info "Rebuilding binaries..."
            build_binaries
            $0 start
            ;;
            
        status)
            check_status
            ;;
            
        logs)
            tail_logs
            ;;
            
        test)
            test_servers
            ;;
        
        preprocess)
            local pbf_file="${2}"
            local output_file="${3:-data/iran_ch.bin}"
            local profile="${4:-car}"
            
            if [ -z "$pbf_file" ]; then
                print_error "PBF file required"
                echo "Usage: $0 preprocess <pbf-file> [output] [profile]"
                exit 1
            fi
            
            if [ ! -f "$pbf_file" ]; then
                print_error "PBF file not found: $pbf_file"
                exit 1
            fi
            
            print_info "Preprocessing OSM data to CH hierarchy"
            echo "  Input:   $pbf_file"
            echo "  Output:  $output_file"
            echo "  Profile: $profile"
            echo
            
            mkdir -p "$(dirname "$output_file")"
            mkdir -p cache
            
            if cargo run --release --bin preprocess -- \
                --input "$pbf_file" \
                --output "$output_file" \
                --cache cache/osm_data.bin \
                --profile "$profile"; then
                print_success "Preprocessing complete!"
                echo
                print_info "You can now use the CH hierarchy:"
                echo "  cargo run --bin routing-cli -- route --hierarchy $output_file --from-lat 35.6892 --from-lon 51.3890 --to-lat 32.6546 --to-lon 51.6680"
            else
                print_error "Preprocessing failed"
                exit 1
            fi
            ;;
        
        routing-bench)
            local hierarchy_file="${2:-data/iran_ch.bin}"
            local num_queries="${3:-1000}"
            
            if [ ! -f "$hierarchy_file" ]; then
                print_error "CH hierarchy not found: $hierarchy_file"
                echo "Run preprocessing first:"
                echo "  $0 preprocess <pbf-file>"
                exit 1
            fi
            
            print_info "Benchmarking routing engine"
            echo "  Hierarchy: $hierarchy_file"
            echo "  Queries:   $num_queries"
            echo
            
            cargo run --release --bin routing-cli -- benchmark \
                --hierarchy "$hierarchy_file" \
                --queries "$num_queries"
            ;;
            
        help|--help|-h)
            show_help
            ;;
            
        *)
            print_error "Unknown command: $command"
            echo
            show_help
            exit 1
            ;;
    esac
}

main "$@"
