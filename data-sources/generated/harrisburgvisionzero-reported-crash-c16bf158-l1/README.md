# Harrisburg Vision Zero — Reported Crash

WorldWideView Rust data-source package for `arcgis.c16bf158bb3b.l1`.

ArcGIS FeatureServer layer 'Reported Crash' from 'HarrisburgVisionZero'. Vision Zero is Harrisburg’s strategy to eliminate traffic fatalities and serious injuries in the city within 10 years. Vision Zero strategies are in use around the country and around the world

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c16bf158bb3b42de84af47c985b9c67b
- Service: https://services5.arcgis.com/9n3LUAMi3B692MBL/arcgis/rest/services/HarrisburgVisionZero/FeatureServer
- Layer: `Reported Crash` (`esriGeometryPoint`)
- Owner: `Engineering5`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
