# Boulder Stolen Bikes

WorldWideView Rust data-source package for `arcgis.0fb10d7ab513.l0`.

ArcGIS FeatureServer layer 'StolenBikes' from 'Boulder Stolen Bikes'. Reports and counts of stolen bicycles reported to the Boulder Police Department. All data points are randomly offset to obscure the original crime location but are in the general area of the offense.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0fb10d7ab5134840bbd260bcafc5eb95
- Service: https://services.arcgis.com/ePKBjXrBZ2vEEgWd/arcgis/rest/services/Stolen_Bikes/FeatureServer
- Layer: `StolenBikes` (`esriGeometryPoint`)
- Owner: `PD_CommunityContact`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
