# Share Electric — Substation

WorldWideView Rust data-source package for `arcgis.8e88a0ad0155.l0`.

ArcGIS FeatureServer layer 'Substation' from 'Share_Electric'. Jefferson PUD electric data to share with County and other local organizations

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8e88a0ad01554c66ba215a77139b2ee3
- Service: https://services1.arcgis.com/Jhms7Iv8JvhFeKQZ/arcgis/rest/services/Share_Electric/FeatureServer
- Layer: `Substation` (`esriGeometryPoint`)
- Owner: `agerrish_jpud`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
