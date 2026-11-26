# Carte Grangent — Routes

WorldWideView Rust data-source package for `arcgis.2d089025f7e1.l1`.

ArcGIS FeatureServer layer 'Routes' from 'Carte_Grangent_WFL1'. Carte des Gorges de la Loire en 1955 avant la mise en eau du barrage

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2d089025f7e1471394f5805d012473c5
- Service: https://services2.arcgis.com/8uevmRlLsZdoxHk8/arcgis/rest/services/Carte_Grangent_WFL1/FeatureServer
- Layer: `Routes` (`esriGeometryPolyline`)
- Owner: `mazagol`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
