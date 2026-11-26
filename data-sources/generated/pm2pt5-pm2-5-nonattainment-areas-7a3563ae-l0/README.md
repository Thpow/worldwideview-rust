# PM2pt5 — PM2.5 Nonattainment Areas

WorldWideView Rust data-source package for `arcgis.7a3563ae4769.l0`.

ArcGIS FeatureServer layer 'PM2.5 Nonattainment Areas' from 'PM2pt5'. DO NOT USE! The Arizona Department of Environmental Quality has compiled this data as a service to our customers using information from various sources. ADEQ cannot ensure that the information is accurate, current or complete. Neither the information presented nor maps derived from them are official documents. All data are provided as is and may co

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7a3563ae47694c52bf12f0ea586fe8c4
- Service: https://services.arcgis.com/SzoH1oFM2apCSkx3/arcgis/rest/services/PM2pt5/FeatureServer
- Layer: `PM2.5 Nonattainment Areas` (`esriGeometryPolygon`)
- Owner: `adeq_gisnp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
