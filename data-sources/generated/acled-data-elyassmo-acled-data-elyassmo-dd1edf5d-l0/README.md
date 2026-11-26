# ACLED Data elyassmo

WorldWideView Rust data-source package for `arcgis.dd1edf5d2720.l0`.

ArcGIS FeatureServer layer 'ACLED_Data_elyassmo' from 'ACLED Data elyassmo'. ACLED Data depicts various forms of violence including pollitical violence, instability, battles, protests, assault of civillians and riots across African nations. This dataset includes specific information such as event type, location, people involved, context, and fatalities. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dd1edf5d27204728bc71bc7817e5ceb5
- Service: https://services1.arcgis.com/9NvE8jKNWWlDGsUJ/arcgis/rest/services/ACLED_Data_elyassmo/FeatureServer
- Layer: `ACLED_Data_elyassmo` (`esriGeometryPoint`)
- Owner: `elyassmo_utoronto`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
