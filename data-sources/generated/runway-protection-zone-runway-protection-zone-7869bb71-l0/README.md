# Runway Protection Zone

WorldWideView Rust data-source package for `arcgis.7869bb71b9f5.l0`.

ArcGIS FeatureServer layer 'Runway_Protection_Zone' from 'Runway Protection Zone'. REQUIRED: A summary of the intentions with which the data set was developed.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7869bb71b9f544bb80989ef261d59921
- Service: https://services.arcgis.com/H9W1xrHipXQYSaRp/arcgis/rest/services/Runway_Protection_Zone/FeatureServer
- Layer: `Runway_Protection_Zone` (`esriGeometryPolygon`)
- Owner: `tyler.price_hutchgov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
