# Called by name from Rust.
-keep class app.wren.mobile.WrenPlugin { *; }
-keep class app.wren.mobile.*Arg { *; }

# Libraries that make their classes by name need the empty constructor. Without it the app stops as soon as it opens.
-keep class * extends androidx.room.RoomDatabase { <init>(); }
-keep class * implements androidx.startup.Initializer { <init>(); }
-keep class * extends androidx.work.ListenableWorker { <init>(...); }
-keep class * implements com.google.firebase.components.ComponentRegistrar { <init>(); }
