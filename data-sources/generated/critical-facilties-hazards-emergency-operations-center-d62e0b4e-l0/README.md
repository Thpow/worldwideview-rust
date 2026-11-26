# critical facilties hazards — Emergency Operations Center

WorldWideView Rust data-source package for `arcgis.d62e0b4eea99.l0`.

ArcGIS FeatureServer layer 'Emergency Operations Center' from 'critical_facilties_hazards'. Critical facilities and hazards used for the Salt Lake County HMP update and associated StoryMap. Data is only guaranteed to be accurate to the time that the HMP maps were printed.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d62e0b4eea994a53866fedf73ebda70c
- Service: https://services2.arcgis.com/EaEIzTgSTIYutToR/arcgis/rest/services/critical_facilties_hazards/FeatureServer
- Layer: `Emergency Operations Center` (`esriGeometryPoint`)
- Owner: `smailloux_ufa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
