-keepattributes *Annotation*,Signature,InnerClasses,EnclosingMethod

# kotlinx.serialization
-keepclassmembers class * {
    @kotlinx.serialization.Serializable <fields>;
}
-keep,includedescriptorclasses class io.github.orphytype.glint.core.**$$serializer { *; }
-keep,includedescriptorclasses class io.github.orphytype.glint.model.**$$serializer { *; }
-keepclassmembers class io.github.orphytype.glint.core.** {
    *** Companion;
}
-keepclassmembers class io.github.orphytype.glint.model.** {
    *** Companion;
}

# Media3 / ExoPlayer
-dontwarn androidx.media3.**
-dontwarn okhttp3.**
-dontwarn okio.**
