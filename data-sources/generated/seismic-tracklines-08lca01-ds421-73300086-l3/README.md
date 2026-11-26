# Seismic Tracklines — 08lca01 DS421

WorldWideView Rust data-source package for `arcgis.73300086cead.l3`.

ArcGIS FeatureServer layer '08LCA01 DS421' from 'Seismic Tracklines'. Trackline data, which represents the vessel position during the survey, for all seismic profiling data collected and published by the USGS St. Petersburg Coastal and Marine Science Center.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=73300086cead4a48a64c4aeecae3d45a
- Service: https://services.arcgis.com/v01gqwM5QqNysAAi/arcgis/rest/services/Seismic_Tracklines/FeatureServer
- Layer: `08LCA01 DS421` (`esriGeometryPolyline`)
- Owner: `bnwilliams@usgs.gov_USGS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
