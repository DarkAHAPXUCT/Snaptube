#!/bin/bash
cd ~/my_native_app
git add .
git commit -m "Update native app" || true
git push
