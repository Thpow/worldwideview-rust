# RNG Facilities — RNG facilities aug2018

WorldWideView Rust data-source package for `arcgis.73584e1cf055.l0`.

ArcGIS FeatureServer layer 'RNG_facilities_aug2018' from 'RNG_Facilities'. U.S. EPA Landfill Methane Outreach Program data of operational renewable natural gas (RNG) production projects.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=73584e1cf055456195204f4d5227fc1a
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/RNG_facilities_aug2018/FeatureServer
- Layer: `RNG_facilities_aug2018` (`esriGeometryPoint`)
- Owner: `laepli_EPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
