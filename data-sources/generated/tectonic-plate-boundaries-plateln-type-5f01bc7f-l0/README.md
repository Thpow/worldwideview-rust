# Tectonic Plate Boundaries — PlateLn Type

WorldWideView Rust data-source package for `arcgis.5f01bc7f78d7.l0`.

ArcGIS FeatureServer layer 'PlateLn_Type' from 'Tectonic Plate Boundaries'. Tectonic plate boundaries determined by earthquakes and verified by other boundaries. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5f01bc7f78d74498aa942455fcd0dc10
- Service: https://services.arcgis.com/BG6nSlhZSAWtExvp/arcgis/rest/services/TectonicPlateBoundaries/FeatureServer
- Layer: `PlateLn_Type` (`esriGeometryPolyline`)
- Owner: `Esri_TESS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
