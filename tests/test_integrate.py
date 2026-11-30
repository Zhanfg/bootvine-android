import importlib.util
from pathlib import Path
import unittest
spec = importlib.util.spec_from_file_location("integrate", Path(__file__).resolve().parents[1]/"tools/integrate.py")
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)
FIXTURE = """bool BootAnimation::preloadAnimation() {
    findBootAnimationFile();
}
bool BootAnimation::threadLoop() {
    // We have no bootanimation file, so we use the stock android logo
    if (mZipFileName.empty()) {
        result = android(mDisplays.front());
    } else {
        result = movie();
    }
    mCallbacks->shutdown();
}
"""
class Integration(unittest.TestCase):
    def test_lifecycle(self):
        result = mod.integrate(FIXTURE)
        self.assertIn("if (!mShuttingDown) return false;", result)
        self.assertIn("eglSwapBuffers", result)
        self.assertIn("checkExit();", result)
        self.assertIn("result = movie();", result)
        self.assertEqual(result.count("mCallbacks->shutdown();"), 1)
    def test_repeat(self):
        with self.assertRaises(ValueError): mod.integrate(mod.integrate(FIXTURE))
    def test_unknown(self):
        with self.assertRaises(ValueError): mod.integrate("unknown")
    def test_duplicate_anchor(self):
        with self.assertRaises(ValueError): mod.integrate(FIXTURE+FIXTURE)
