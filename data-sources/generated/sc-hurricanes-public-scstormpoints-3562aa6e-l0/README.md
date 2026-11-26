# SC Hurricanes Public — SC Storm Points

WorldWideView Rust data-source package for `arcgis.3562aa6efd56.l0`.

ArcGIS FeatureServer layer 'SCStormPoints' from 'SC_Hurricanes_Public'. Storm tracks for tropical cyclones - Atlantic basin tropical storms and hurricanes - that impacted the State of South Carolina.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3562aa6efd564346a08cb8182d621e96
- Service: https://services.arcgis.com/acgZYxoN5Oj8pDLa/arcgis/rest/services/SC_Hurricanes_Public/FeatureServer
- Layer: `SCStormPoints` (`esriGeometryPoint`)
- Owner: `clarkrl_scdnr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
