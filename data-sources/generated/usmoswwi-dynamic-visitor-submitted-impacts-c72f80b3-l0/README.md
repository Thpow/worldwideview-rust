# USMoSWWI Dynamic — Visitor Submitted Impacts

WorldWideView Rust data-source package for `arcgis.c72f80b3dfcb.l0`.

ArcGIS FeatureServer layer 'Visitor Submitted Impacts' from 'USMoSWWI_Dynamic'. This map contains six layers of data which represent oil and gas extraction related activty that is either suspected or confirmed to have resulted in groundwater contamination events.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c72f80b3dfcb45d8a6b09490de696e11
- Service: https://services.arcgis.com/jDGuO8tYggdCCnUJ/arcgis/rest/services/USMoSWWI_Dynamic/FeatureServer
- Layer: `Visitor Submitted Impacts` (`esriGeometryPoint`)
- Owner: `FracTrackerAlliance`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
