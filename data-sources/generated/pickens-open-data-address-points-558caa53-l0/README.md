# Pickens Open data — Address Points

WorldWideView Rust data-source package for `arcgis.558caa53cb18.l0`.

ArcGIS FeatureServer layer 'Address Points' from 'Pickens_Open_data'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=558caa53cb1842f298a94983d6a14b9b
- Service: https://services1.arcgis.com/59960rq18IxUcAVI/arcgis/rest/services/Pickens_Open_data/FeatureServer
- Layer: `Address Points` (`esriGeometryPoint`)
- Owner: `GISpickens`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
