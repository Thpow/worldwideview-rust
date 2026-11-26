# Agricultural Districts

WorldWideView Rust data-source package for `arcgis.8866b06b6f24.l0`.

ArcGIS FeatureServer layer 'Agricultural_Districts' from 'Agricultural Districts'. REQUIRED: A summary of the intentions with which the data set was developed.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8866b06b6f244a86983992f4ab543b60
- Service: https://services3.arcgis.com/Sq7KUOgahdDkqoAp/arcgis/rest/services/Agricultural_Districts/FeatureServer
- Layer: `Agricultural_Districts` (`esriGeometryPolygon`)
- Owner: `jcraigmile_wyco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
