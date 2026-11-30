        // Original Bootvine Android code. Runs inside the stock EGL lifecycle.
        mCallbacks->init({});
        const char* const keys[] = {
            "init.svc.servicemanager", "init.svc.hwservicemanager",
            "init.svc.logd", "init.svc.surfaceflinger", "init.svc.zygote",
            "init.svc.zygote_secondary", "init.svc.bootanim", "sys.boot_completed"
        };
        result = false;
        while (!exitPending()) {
            checkExit();
            if (exitPending()) break;
            processDisplayEvents();
            if (mDisplays.empty()) break;
            const auto& d = mDisplays.front();
            if (eglMakeCurrent(mEgl, d.eglSurface, d.eglSurface, mEglContext) == EGL_FALSE) break;
            glViewport(0, 0, d.width, d.height);
            glDisable(GL_SCISSOR_TEST);
            glClearColor(0.015f, 0.025f, 0.03f, 1.f);
            glClear(GL_COLOR_BUFFER_BIT);
            glEnable(GL_SCISSOR_TEST);
            const int margin = d.width / 10;
            const int row = d.height / 16;
            for (unsigned i = 0; i < sizeof(keys)/sizeof(keys[0]); ++i) {
                char value[PROPERTY_VALUE_MAX] = {};
                property_get(keys[i], value, "");
                const bool observed = strcmp(value, "running") == 0 ||
                    (i == 7 && strcmp(value, "1") == 0);
                const bool restarting = strcmp(value, "restarting") == 0;
                glScissor(margin, d.height - (int(i)+3)*row,
                          d.width - 2*margin, row/3);
                if (observed) glClearColor(.22f,.72f,.42f,1.f);
                else if (restarting) glClearColor(.9f,.55f,.12f,1.f);
                else glClearColor(.17f,.23f,.26f,1.f);
                glClear(GL_COLOR_BUFFER_BIT);
            }
            glDisable(GL_SCISSOR_TEST);
            if (eglSwapBuffers(mEgl, d.eglSurface) == EGL_FALSE) break;
            usleep(100000);
        }
