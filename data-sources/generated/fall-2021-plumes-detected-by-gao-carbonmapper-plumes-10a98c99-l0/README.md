# Fall 2021 Plumes detected by GAO - Carbon Mapper — Plumes

WorldWideView Rust data-source package for `arcgis.10a98c998f26.l0`.

ArcGIS FeatureServer layer 'Plumes' from 'Fall 2021 Plumes detected by GAO - CarbonMapper'. This dataset includes the detections of individual CH4 plumes during the Fall 2021 deployment of the GAO aircraft in the Permian Basin by CarbonMapper. Operator attribution for each plume is determined by EDF. Additional details on the data collection are available in the project methodology here: https://www.edf.org/sites/default/files/documents/P

- ArcGIS item: https://www.arcgis.com/home/item.html?id=10a98c998f264570939b507d324e8330
- Service: https://services6.arcgis.com/HJzJQeO8rbTv2jiF/arcgis/rest/services/Fall_2021_Plumes/FeatureServer
- Layer: `Plumes` (`esriGeometryPoint`)
- Owner: `StoneEnvironmental_edfmaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
