#!/bin/bash

# Debug test to see what commands are received
cd "/home/abdelrahmanelsayed/PC/CLIQ (copy)/my-maven-project/target"

echo "Testing command processing..."
echo "help" | timeout 10 java -jar CLIQ-1.0.0-cli.jar ../test_vqe.cliq 2>&1 | grep -E "(cliq>|Unknown|===|Available)"