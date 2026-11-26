# Stormwater Monitors

WorldWideView Rust data-source package for `arcgis.e24ae2376e43.l0`.

ArcGIS FeatureServer layer 'Stormwater Monitors' from 'Stormwater Monitors'. Sites maintained by the City of Salem Public Works Stormwater Quality section, including stream stage, stream flow, rainfall, water quality, and ambient air temperature monitors.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e24ae2376e4340219187fea8a898cebb
- Service: https://services.arcgis.com/kIA6yS9KDGqZL7U3/arcgis/rest/services/Stormwater_Monitors/FeatureServer
- Layer: `Stormwater Monitors` (`esriGeometryPoint`)
- Owner: `SalemGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
