classWriter.visit(V11, ACC_FINAL | ACC_SUPER, "app/kabewe/engine/FitPresets", null, "java/lang/Object", null);
classWriter.visitNestMember("app/kabewe/engine/FitPresets$Entry");
classWriter.visitInnerClass("app/kabewe/engine/FitPresets$Entry", "app/kabewe/engine/FitPresets", "Entry", ACC_FINAL | ACC_STATIC);
classWriter.visitInnerClass("android/content/SharedPreferences$Editor", "android/content/SharedPreferences", "Editor", ACC_PUBLIC | ACC_STATIC | ACC_ABSTRACT | ACC_INTERFACE);
{
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_STATIC, "KEY", "Ljava/lang/String;", null, "fitPresets");
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PRIVATE | ACC_STATIC, "BUILTIN", "[Lapp/kabewe/engine/FitPresets$Entry;", null, null);
fieldVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE, "<init>", "()V", null, null);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitMethodInsn(INVOKESPECIAL, "java/lang/Object", "<init>", "()V", false);
methodVisitor.visitInsn(RETURN);
methodVisitor.visitMaxs(0, 0);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "all", "(Landroid/content/SharedPreferences;)Ljava/util/ArrayList;", "(Landroid/content/SharedPreferences;)Ljava/util/ArrayList<Lapp/kabewe/engine/FitPresets$Entry;>;", null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "custom", "(Landroid/content/SharedPreferences;)Ljava/util/ArrayList;", "(Landroid/content/SharedPreferences;)Ljava/util/ArrayList<Lapp/kabewe/engine/FitPresets$Entry;>;", null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "validationError", "(Landroid/content/SharedPreferences;Ljava/lang/String;)Ljava/lang/String;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "save", "(Landroid/content/SharedPreferences;Ljava/lang/String;Ljava/lang/String;)Z", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "remove", "(Landroid/content/SharedPreferences;Ljava/lang/String;)Z", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE | ACC_STATIC | ACC_NATIVE, "read", "(Landroid/content/SharedPreferences;)Lorg/json/JSONArray;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC, "<clinit>", "()V", null, null);
methodVisitor.visitLdcInsn("kabewe");
methodVisitor.visitMethodInsn(INVOKESTATIC, "java/lang/System", "loadLibrary", "(Ljava/lang/String;)V", false);
methodVisitor.visitMethodInsn(INVOKESTATIC, "app/kabewe/engine/FitPresets", "rustStatic", "()V", false);
methodVisitor.visitInsn(RETURN);
methodVisitor.visitMaxs(0, 0);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE | ACC_STATIC | ACC_NATIVE, "rustStatic", "()V", null, null);
methodVisitor.visitEnd();
}
