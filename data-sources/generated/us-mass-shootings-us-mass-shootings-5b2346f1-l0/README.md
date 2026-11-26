# US Mass Shootings

WorldWideView Rust data-source package for `arcgis.5b2346f1df72.l0`.

ArcGIS FeatureServer layer 'US_Mass_Shootings' from 'US_Mass_Shootings'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5b2346f1df724be68d066665df114ab0
- Service: https://services.arcgis.com/WQ9KVmV6xGGMnCiQ/arcgis/rest/services/US_Mass_Shootings/FeatureServer
- Layer: `US_Mass_Shootings` (`esriGeometryPoint`)
- Owner: `bflanagan_bureau`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
