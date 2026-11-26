# Street Lighting

WorldWideView Rust data-source package for `arcgis.ab0e0d2926cb.l0`.

ArcGIS FeatureServer layer 'Street Lighting' from 'Street Lighting'. Location of lighting columns, lit signs, bollards and feeder pillars in Lancashire, with faults highlighted.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ab0e0d2926cb44a089a6caa45661cf04
- Service: https://services-eu1.arcgis.com/9MmxkLJT84uEwsJx/arcgis/rest/services/Street_Lighting/FeatureServer
- Layer: `Street Lighting` (`esriGeometryPoint`)
- Owner: `LCCOpenData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
