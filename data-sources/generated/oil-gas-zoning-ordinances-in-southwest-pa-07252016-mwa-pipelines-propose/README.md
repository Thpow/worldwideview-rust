# MWA pipelines proposed

WorldWideView Rust data-source package for `arcgis.268955efa5c9.l0`.

ArcGIS FeatureServer layer 'MWA_pipelines_proposed' from 'Oil & Gas zoning ordinances in Southwest PA 07252016'. Map of municipal & county zoning ordinances related to oil and gas development in southwestern Pennsylvania.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=268955efa5c942e086fe7546b872aa1f
- Service: https://services.arcgis.com/jDGuO8tYggdCCnUJ/arcgis/rest/services/MWA_OG_zoning_map/FeatureServer
- Layer: `MWA_pipelines_proposed` (`esriGeometryPolyline`)
- Owner: `maps_ft`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
