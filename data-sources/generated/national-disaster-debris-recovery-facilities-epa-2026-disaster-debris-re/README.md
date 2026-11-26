# National Disaster Debris Recovery Facilities (EPA 2026) — Disaster Debris Recovery Data

WorldWideView Rust data-source package for `arcgis.9bb31b863df0.l0`.

ArcGIS FeatureServer layer 'Disaster_Debris_Recovery_Data' from 'National Disaster Debris Recovery Facilities (EPA 2026)'. This EPA dataset contains national-scale Disaster Debris Recovery locations for the United States. These vector data were organized to promote the proper recovery, recycling, and disposal of disaster debris.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9bb31b863df0491aa209cc91d15defb1
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/EPA_Disaster_Debris_Recovery_Data/FeatureServer
- Layer: `Disaster_Debris_Recovery_Data` (`esriGeometryPoint`)
- Owner: `EPA_GEO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
