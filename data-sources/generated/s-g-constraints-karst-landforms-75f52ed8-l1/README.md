# S G Constraints — Karst Landforms

WorldWideView Rust data-source package for `arcgis.75f52ed856ad.l1`.

ArcGIS FeatureServer layer 'Karst Landforms' from 'S_G Constraints'. S&G Constraints as Received from ROD. Source: https://docs.b360.autodesk.com/projects/5e64d2f0-0d34-4047-8d5b-6c624fa8105f/folders/urn:adsk.wipprod:fs.folder:co.VV8dzcpzRFa7P0fcSmGGAw/detail MR trimmed this data to remove areas far outside CSA

- ArcGIS item: https://www.arcgis.com/home/item.html?id=75f52ed856ad41178e7e1aeafbdc5417
- Service: https://services5.arcgis.com/Wm9VQDykj8uj2c8Q/arcgis/rest/services/S_G_Constraints/FeatureServer
- Layer: `Karst Landforms` (`esriGeometryPoint`)
- Owner: `mrobb@sligococo.ie`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
