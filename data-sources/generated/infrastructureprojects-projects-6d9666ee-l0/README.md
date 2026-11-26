# Infrastructure Projects (SDuncan HCP4)

WorldWideView Rust data-source package for `arcgis.6d9666ee34ad.l0`.

ArcGIS FeatureServer layer 'Projects' from 'InfrastructureProjects'. A feature layer used to store infrastructure projects.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6d9666ee34ad4f3498fb9f5a95dff825
- Service: https://services.arcgis.com/su8ic9KbA7PYVxPS/arcgis/rest/services/InfrastructureProjects_83cdc723dc4a4b729f6e023e54b41155/FeatureServer
- Layer: `Projects` (`esriGeometryPolygon`)
- Owner: `SDuncan_HCP4`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
