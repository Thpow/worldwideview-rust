# Emergency Shelters (HCCDA) - Public — emergency shelters

WorldWideView Rust data-source package for `arcgis.3e802a3f0a98.l0`.

ArcGIS FeatureServer layer 'emergency_shelters' from 'Emergency Shelters (HCCDA) - Public'. Hazard Impact Map - Emergency Shelters Layer (Public View). Shelters activated during events will be posted and announced for each event. Not all shelters will be activated.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3e802a3f0a98407eaf22b096e5aca071
- Service: https://services1.arcgis.com/C2LPusZs5OXNGFDn/arcgis/rest/services/Emergency_Shelters_(HCCDA)_Public/FeatureServer
- Layer: `emergency_shelters` (`esriGeometryPoint`)
- Owner: `GIS.HCCDA.Admin@hawaiicounty.gov_hawaiicountygis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
