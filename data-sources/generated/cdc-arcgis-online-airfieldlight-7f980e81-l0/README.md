# CDC ArcGIS Online — airfieldlight

WorldWideView Rust data-source package for `arcgis.7f980e810ee4.l0`.

ArcGIS FeatureServer layer 'airfieldlight' from 'CDC_ArcGIS_Online'. CDC

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7f980e810ee4443985b097f0d42db067
- Service: https://services5.arcgis.com/k6rZTDGNZ7Srk5IB/arcgis/rest/services/CDC_ArcGIS_Online/FeatureServer
- Layer: `airfieldlight` (`esriGeometryPoint`)
- Owner: `GDA_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
