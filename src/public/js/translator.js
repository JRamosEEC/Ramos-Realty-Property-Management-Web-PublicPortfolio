document.addEventListener("DOMContentLoaded", () => {
    const editor = document.querySelector("[rrpm-translation-editor]");
    const input = document.querySelector("[rrpm-translation-input]");

    function openTranslationEditor(translationElement) {
        editor.querySelector("[rrpm-translation-namespace]").value = translationElement.getAttribute("translation-namespace");
        editor.querySelector("[rrpm-translation-tag]").value = translationElement.getAttribute("translation-tag");
        document.querySelectorAll('[rrpm-translation]').forEach((element) => {
            element.style.anchorName = "none";
        });
        translationElement.style.anchorName = "--active-translation";

        editor.querySelector("[rrpm-translation-input]").value = "";
        fetch("/rest/translation/fetch", {
            method: "POST",
            headers: {
              'Accept': 'application/json',
              'Content-Type': 'application/json'
            },
            body: JSON.stringify({
                tag: editor.querySelector("[rrpm-translation-tag]").value,
                namespace: editor.querySelector("[rrpm-translation-namespace]").value
            })
        }).then(function(res) {
            if (res.ok) {
                return res.json(); // Returns a second Promise
            }
            console.log(res);
        }).then(function(data) {
            editor.querySelector("[rrpm-translation-input]").value = data.content ?? "";
        }).catch(function(res) {
            console.log(res);
        });
        editor.showPopover();
    };

    let clickTimer = null;
    document.addEventListener("click", (event) => {
        if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey || event.button !== 0) {
            return; /* Don't intercept modified clicks or non-left clicks. */
        }

        let element = $(event.target);
        if (!element || !element.is('[rrpm-translation]')) {
            element = element.closest("a[href], button");
            if (element && !element.is('[rrpm-translation]')) {
                element = element.closest("[rrpm-translation]");
            }
        }
        if (element && element.is('[rrpm-translation]')) {
            element = element.eq(0)[0]; /* Switch To Vanilla JS Every Where */
            event.preventDefault();
            if (event.detail >= 2) {
                clearTimeout(clickTimer);
                clickTimer = null;
                openTranslationEditor(element);
                return;
            }

            clearTimeout(clickTimer);
            clickTimer = setTimeout(() => {
                clickTimer = null;
                if (element.matches("a[href]")) {
                    window.location.href = element.href;
                } else if (!element.hasAttribute('rrpm-translation')) {
                    element.click();
                }
            }, 250);
        }
    });
    $(document).on("click", "[rrpm-translation-cancel]", function () {
        editor.hidePopover();
    });
    $(document).on("click", "[rrpm-translation-save]", function () {
        const tag = editor.querySelector("[rrpm-translation-tag]").value;
        const namespace = editor.querySelector("[rrpm-translation-namespace]").value;
        cookieStore.get("translation-auth").then((auth) => {
            fetch("/rest/translation/save", {
                method: "POST",
                headers: {
                  'Accept': 'application/json',
                  'Content-Type': 'application/json'
                },
                body: JSON.stringify({
                    auth: auth ? auth.value : (new URLSearchParams(window.location.search)).get("auth"),
                    tag: tag,
                    namespace: namespace,
                    content: editor.querySelector("[rrpm-translation-input]").value
                })
            }).then(function(res) {
                if (res.ok) {
                    return res.json(); // Returns a second Promise
                }
                console.log(res);
            }).then(function(data) {
                fetch("/rest/translation/fetch", {
                    method: "POST",
                    headers: {
                      'Accept': 'application/json',
                      'Content-Type': 'application/json'
                    },
                    body: JSON.stringify({ tag: tag, namespace: namespace })
                }).then(function(res) {
                    if (res.ok) {
                        return res.json(); // Returns a second Promise
                    }
                    console.log(res);
                }).then(function(data) {
                    $('[rrpm-translation][translation-tag="' + tag + '"][translation-namespace="' + namespace + '"]').html(data.rendered_content);
                }).catch(function(res) {
                    console.log(res);
                });
            }).catch(function(res) {
                console.log(res);
            });
        });
    });
});
