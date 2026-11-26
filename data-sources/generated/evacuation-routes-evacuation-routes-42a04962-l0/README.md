# Evacuation Routes

WorldWideView Rust data-source package for `arcgis.42a04962683a.l0`.

ArcGIS FeatureServer layer 'Evacuation Routes' from 'Evacuation Routes'. Primary roads used for high volume traffic during Tropical Cyclone evacuations to relocate people inland

- ArcGIS item: https://www.arcgis.com/home/item.html?id=42a04962683a4c9b9a3b8aa790efb899
- Service: https://services3.arcgis.com/feUM6sTOP0Mfde8s/arcgis/rest/services/Evacuation_Routes/FeatureServer
- Layer: `Evacuation Routes` (`esriGeometryPolyline`)
- Owner: `tsjohnson_CCBOC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
