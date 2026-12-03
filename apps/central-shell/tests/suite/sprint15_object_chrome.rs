include!("support/sprint15_harness.rs");

use db_core::ObjectType;

fn create(session: &Session, object_type: ObjectType, title: &str) -> String {
    session
        .vault
        .borrow()
        .create_object(SPACE, object_type, title, None)
        .expect("create")
        .id
}

fn focus(session: &Session, object_id: &str) {
    session
        .vault
        .borrow()
        .focus_object_chrome(SPACE, object_id)
        .expect("focus");
}

/// Dewey: `CVS.BLK.140.001.DSK`
pub fn cvs_blk_140_001() {
    run_test(|session| async move {
        for (object_type, title) in [
            (ObjectType::Document, "Doc"),
            (ObjectType::Note, "Note"),
            (ObjectType::Task, "Task"),
            (ObjectType::Person, "Person"),
            (ObjectType::Bookmark, "Bookmark"),
            (ObjectType::Query, "Query"),
            (ObjectType::Collection, "Collection"),
            (ObjectType::Image, "Image"),
        ] {
            create(&session, object_type, title);
        }
        show(&session);
        let catalog = click(&session.window, "CVS.BLK.140.001.DSK").await?;
        let expected = "document:document,note:note,task:task,profile:profile,bookmark:bookmark,query:query,collection:collection,media:media";
        if catalog != expected {
            return Err(format!("layout catalog {catalog}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.130.101.DSK`
pub fn cvs_blk_130_101() {
    run_test(|session| async move {
        let note = create(&session, ObjectType::Note, "Field note");
        let reading = create(&session, ObjectType::Collection, "Reading");
        session
            .vault
            .borrow()
            .set_object_property(&note, "author", "text", "Ada", true)
            .expect("author");
        session
            .vault
            .borrow()
            .set_object_property(&note, "attachment", "text", "file.pdf", true)
            .expect("file");
        session
            .vault
            .borrow()
            .set_object_property(&note, "secret", "text", "nope", false)
            .expect("secret");
        session.vault.borrow().apply_object_chrome(
            SPACE,
            "assign-zones",
            r#"{"type_key":"note","draft":"status=featured,author=sidebar,attachment=files,secret=hidden"}"#,
        ).expect("zones");
        session
            .vault
            .borrow()
            .file_under_collection(SPACE, &note, &reading)
            .expect("file");
        session
            .vault
            .borrow()
            .set_collection_property(&note, &reading, "genre", "Essay")
            .expect("genre");
        focus(&session, &note);
        paint(&session);
        show(&session);
        let sidebar = click(&session.window, "CVS.BLK.130.101.DSK").await?;
        let featured = value(&session.window, "CVS.BLK.120.102.DSK")?;
        if !sidebar.contains("type:Note:author=Ada")
            || !sidebar.contains("collection:Reading:genre=Essay")
        {
            return Err(format!("sidebar {sidebar}"));
        }
        if sidebar.contains("status")
            || sidebar.contains("attachment")
            || sidebar.contains("secret")
        {
            return Err(format!(
                "sidebar included a non-sidebar property: {sidebar}"
            ));
        }
        if !featured.contains("status=Backlog") || featured.contains("author=") {
            return Err(format!("featured header {featured}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.SCM.410.101.DSK`
pub fn cvs_scm_410_101() {
    run_test(|session| async move {
        chrome(&session).set_focus_type(SharedString::from("note"));
        chrome(&session).set_settings_draft(SharedString::from(
            "singular=Page;plural=Pages;icon=article;layout=document;align=left;width=full;draw=line",
        ));
        show(&session);
        let line = click(&session.window, "CVS.SCM.410.101.DSK").await?;
        let expected = "singular:Page;plural:Pages;icon:article;layout:document;align:left;width:full;draw:line";
        if line != expected {
            return Err(format!("type settings {line}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.SCM.410.201.DSK`
pub fn cvs_scm_410_201() {
    run_test(|session| async move {
        chrome(&session).set_focus_type(SharedString::from("note"));
        chrome(&session).set_placement_draft(SharedString::from(
            "status=featured,author=sidebar,attachment=files,secret=hidden",
        ));
        show(&session);
        let line = click(&session.window, "CVS.SCM.410.201.DSK").await?;
        let expected = "attachment=files,author=sidebar,secret=hidden,status=featured";
        if line != expected {
            return Err(format!("placements {line}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.SCM.410.202.DSK`
pub fn cvs_scm_410_202() {
    run_test(|session| async move {
        let template = session
            .vault
            .borrow()
            .save_template_bytes(SPACE, None, "Default note", "note", b"seed".to_vec())
            .expect("template");
        chrome(&session).set_focus_type(SharedString::from("note"));
        chrome(&session).set_defaults_draft(SharedString::from(
            format!("template={};view=board", template.id).as_str(),
        ));
        show(&session);
        let line = click(&session.window, "CVS.SCM.410.202.DSK").await?;
        let expected = format!("template:{};view:board", template.id);
        if line != expected {
            return Err(format!("defaults {line}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.410.001.DSK`
pub fn cvs_blk_410_001() {
    run_test(|session| async move {
        let note = create(&session, ObjectType::Note, "Locked");
        session
            .vault
            .borrow()
            .set_object_property(&note, "readonly", "checkbox", "true", true)
            .expect("lock");
        focus(&session, &note);
        paint(&session);
        show(&session);
        let actions = value(&session.window, "CVS.BLK.410.001.DSK")?;
        if actions != "copy-link" {
            return Err(format!("menu offered {actions}"));
        }
        click(&session.window, "CVS.BLK.410.001.DSK").await?;
        let duplicate = by_label(&session.window, "CVS.BLK.410.203.DSK");
        let link = by_label(&session.window, "CVS.BLK.410.204.DSK");
        if !duplicate.is_empty() || link.len() != 1 {
            return Err(format!(
                "readonly menu duplicate {} link {}",
                duplicate.len(),
                link.len()
            ));
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.410.202.DSK`
pub fn cvs_blk_410_202() {
    run_test(|session| async move {
        let note = create(&session, ObjectType::Note, "Layout");
        focus(&session, &note);
        paint(&session);
        chrome(&session).set_layout_draft(SharedString::from("media"));
        show(&session);
        click(&session.window, "CVS.BLK.410.001.DSK").await?;
        let line = click(&session.window, "CVS.BLK.410.202.DSK").await?;
        if line != "recommended:note;active:media" {
            return Err(format!("layout override {line}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.410.203.DSK`
pub fn cvs_blk_410_203() {
    run_test(|session| async move {
        let note = create(&session, ObjectType::Note, "Source");
        session
            .vault
            .borrow()
            .set_object_property(&note, "body", "text", "Hello body", true)
            .expect("body");
        session
            .vault
            .borrow()
            .set_object_property(&note, "genre", "text", "Essay", true)
            .expect("genre");
        session
            .vault
            .borrow()
            .save_object_automerge_bytes(&note, b"block-body".to_vec())
            .expect("bytes");
        session
            .vault
            .borrow()
            .attach_file_blob(&note, "attachment", b"raw-bytes")
            .expect("blob");
        session
            .vault
            .borrow()
            .remember_saved_view(&note, "view-saved-1")
            .expect("view");
        focus(&session, &note);
        paint(&session);
        show(&session);
        click(&session.window, "CVS.BLK.410.001.DSK").await?;
        let proof = click(&session.window, "CVS.BLK.410.203.DSK").await?;
        for piece in [
            "body:same",
            "genre:Essay",
            "source-files:1",
            "copy-files:0",
            "source-views:1",
            "copy-views:0",
        ] {
            if !proof.contains(piece) {
                return Err(format!("duplicate proof {proof} missing {piece}"));
            }
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.410.204.DSK`
pub fn cvs_blk_410_204() {
    run_test(|session| async move {
        let note = create(&session, ObjectType::Note, "Alpha Title");
        focus(&session, &note);
        paint(&session);
        show(&session);
        click(&session.window, "CVS.BLK.410.001.DSK").await?;
        let link = click(&session.window, "CVS.BLK.410.204.DSK").await?;
        session
            .vault
            .borrow()
            .update_object_title(&note, "Beta Title")
            .expect("rename");
        let again = click(&session.window, "CVS.BLK.410.204.DSK").await?;
        let expected = format!("central://space/{SPACE}/object/{note}");
        if link != expected
            || again != expected
            || again.contains("Alpha")
            || again.contains("Beta")
        {
            return Err(format!("link {link} -> {again}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.410.205.DSK` — use as template via `ui/templates/editor.slint`.
pub fn cvs_blk_410_205() {
    run_test(|session| async move {
        let note = create(&session, ObjectType::Note, "Stamp");
        focus(&session, &note);
        paint(&session);
        show(&session);
        let bridge = session.window.global::<central_shell::TemplatesUiBridge>();
        bridge.set_chrome_object_id(SharedString::from(note.as_str()));
        bridge.set_editor_label(SharedString::from("Stamp template"));
        let proof = click(&session.window, "CVS.BLK.410.205.DSK").await?;
        if !proof.starts_with("template:") {
            return Err(format!("template proof {proof}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.SHR.410.401.DSK`
pub fn cvs_shr_410_401() {
    run_test(|session| async move {
        let note = create(&session, ObjectType::Note, "Public");
        session
            .vault
            .borrow()
            .set_object_property(&note, "vault_note", "text", "vault-only-secret", false)
            .expect("private");
        focus(&session, &note);
        paint(&session);
        show(&session);
        click(&session.window, "CVS.BLK.410.001.DSK").await?;
        let published = click(&session.window, "CVS.SHR.410.401.DSK").await?;
        if !published.contains("state:published")
            || !published.contains("ucan:")
            || !published.contains("acl:0")
            || !published.contains("private:stripped")
            || !published.contains("readable:yes")
            || published.contains("vault-only-secret")
        {
            return Err(format!("publish {published}"));
        }
        let down = click(&session.window, "CVS.SHR.410.401.DSK").await?;
        if !down.contains("state:down")
            || !down.contains("readable:no")
            || !down.contains("acl:0")
            || !down.contains("origin-intact:yes")
            || down.contains("vault-only-secret")
        {
            return Err(format!("take down {down}"));
        }
        let grants = session
            .vault
            .borrow()
            .list_share_grants(&SPACE.to_string())
            .expect("grants");
        if !grants.is_empty() {
            return Err(format!("publish created {} share grants", grants.len()));
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.160.101.DSK`
pub fn cvs_blk_160_101() {
    run_test(|session| async move {
        let note = create(&session, ObjectType::Note, "Alpha");
        session
            .vault
            .borrow()
            .record_object_revision(SPACE, &note)
            .expect("rev1");
        session
            .vault
            .borrow()
            .update_object_title(&note, "Beta")
            .expect("rename");
        session
            .vault
            .borrow()
            .record_object_revision(SPACE, &note)
            .expect("rev2");
        focus(&session, &note);
        paint(&session);
        show(&session);
        let history = click(&session.window, "CVS.BLK.160.101.DSK").await?;
        let rows: Vec<&str> = history.split('|').collect();
        if rows.len() != 2 || !rows[0].contains(":Alpha:1:") || !rows[1].contains(":Beta:2:") {
            return Err(format!("history {history}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.160.201.DSK`
pub fn cvs_blk_160_201() {
    run_test(|session| async move {
        let note = create(&session, ObjectType::Note, "Alpha");
        session
            .vault
            .borrow()
            .record_object_revision(SPACE, &note)
            .expect("rev1");
        session
            .vault
            .borrow()
            .update_object_title(&note, "Beta")
            .expect("rename");
        session
            .vault
            .borrow()
            .record_object_revision(SPACE, &note)
            .expect("rev2");
        focus(&session, &note);
        paint(&session);
        show(&session);
        let before = value(&session.window, "CVS.BLK.160.101.DSK")?;
        let proof = click(&session.window, "CVS.BLK.160.201.DSK").await?;
        let after = value(&session.window, "CVS.BLK.160.101.DSK")?;
        let first_before = before.split('|').next().unwrap_or("");
        let first_after = after.split('|').next().unwrap_or("");
        let before_count = before.split('|').count();
        let after_count = after.split('|').count();
        if first_before != first_after || after_count != before_count + 1 {
            return Err(format!("history rewritten {before} -> {after}"));
        }
        if !proof.contains("intact:yes")
            || !proof.contains("object-title:Alpha")
            || !proof.contains("prior-seq:1") && !proof.contains(":Alpha:1:")
        {
            return Err(format!("restore {proof}"));
        }
        if !proof.contains(":Alpha:1:") && !proof.contains(":Alpha:") {
            return Err(format!("restore missing prior {proof}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.400.201.DSK`
pub fn cvs_blk_400_201() {
    run_test(|session| async move {
        let template = session
            .vault
            .borrow()
            .save_template_bytes(SPACE, None, "Starter", "note", b"starter-body".to_vec())
            .expect("template");
        show(&session);
        chrome(&session).set_create_attempt(SharedString::from("begin"));
        let began = click(&session.window, "CVS.BLK.400.201.DSK").await?;
        if began != "step:type;focused:false;type:;template:" {
            return Err(format!("begin {began}"));
        }
        if !by_label(&session.window, "CVS.BLK.110.201.DSK").is_empty() {
            return Err("editor focused before a type was chosen".into());
        }
        chrome(&session).set_create_attempt(SharedString::from("template"));
        chrome(&session).set_pending_template(SharedString::from(template.id.as_str()));
        let early = click(&session.window, "CVS.BLK.400.201.DSK").await?;
        if early != began || !by_label(&session.window, "CVS.BLK.110.201.DSK").is_empty() {
            return Err(format!("template accepted before type: {early}"));
        }
        chrome(&session).set_create_attempt(SharedString::from("type"));
        chrome(&session).set_pending_type(SharedString::from("note"));
        let typed = click(&session.window, "CVS.BLK.400.201.DSK").await?;
        if typed != "step:template;focused:false;type:note;template:" {
            return Err(format!("type step {typed}"));
        }
        if !by_label(&session.window, "CVS.BLK.110.201.DSK").is_empty() {
            return Err("editor focused before a template was chosen".into());
        }
        chrome(&session).set_create_attempt(SharedString::from("template"));
        let ready = click(&session.window, "CVS.BLK.400.201.DSK").await?;
        let expected = format!(
            "step:editor;focused:true;type:note;template:{}",
            template.id
        );
        if ready != expected {
            return Err(format!("editor step {ready}"));
        }
        if by_label(&session.window, "CVS.BLK.110.201.DSK").len() != 1 {
            return Err("editor did not take focus after the template".into());
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.110.204.DSK`
pub fn cvs_blk_110_204() {
    run_test(|session| async move {
        let note = create(&session, ObjectType::Note, "Covered");
        session
            .vault
            .borrow()
            .set_object_property(&note, "icon", "text", "star", true)
            .expect("icon");
        focus(&session, &note);
        chrome(&session).set_cover_draft(SharedString::from("cover.png"));
        chrome(&session).set_focal_draft(SharedString::from("0.25,0.80"));
        show(&session);
        let first = click(&session.window, "CVS.BLK.110.204.DSK").await?;
        if first != "cover:cover.png@0.25,0.80;icon:star" {
            return Err(format!("cover {first}"));
        }
        session
            .vault
            .borrow()
            .set_object_property(&note, "icon", "text", "home", true)
            .expect("icon2");
        let second = click(&session.window, "CVS.BLK.110.204.DSK").await?;
        if second != "cover:cover.png@0.25,0.80;icon:home" {
            return Err(format!("cover followed the icon: {second}"));
        }
        Ok(())
    });
}
