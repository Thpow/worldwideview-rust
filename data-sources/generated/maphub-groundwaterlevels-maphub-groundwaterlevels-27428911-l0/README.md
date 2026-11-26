# maphub groundwaterlevels

WorldWideView Rust data-source package for `arcgis.27428911b042.l0`.

ArcGIS FeatureServer layer 'maphub_groundwaterlevels' from 'maphub_groundwaterlevels'. Daily Groundwater Level Data. Analysis of near real-time data from Provincial Groundwater Observation Well Network from the B.C. Ministry of Environment and Climate Change Strategy. Developed by the River Forecast Centre.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=27428911b04249a88cf1aa51c6f2584d
- Service: https://services6.arcgis.com/ubm4tcTYICKBpist/arcgis/rest/services/maphub_groundwaterlevels/FeatureServer
- Layer: `maphub_groundwaterlevels` (`esriGeometryPoint`)
- Owner: `EM.RFC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
