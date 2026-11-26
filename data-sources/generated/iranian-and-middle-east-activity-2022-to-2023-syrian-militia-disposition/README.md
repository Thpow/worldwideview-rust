# Syrian Militia Disposition 2023

WorldWideView Rust data-source package for `arcgis.37b36a7d9708.l12`.

ArcGIS FeatureServer layer 'Syrian Militia Disposition 2023' from 'Iranian and Middle East Activity 2022 to 2023'. Web map showing Syrian Militia Disposition, Israeli Airstrikes, Iranian attacks on US, US attacks on Iran, Iranian Protests, and Iranian poisonings.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=37b36a7d97084f84a6c089be4b0952d3
- Service: https://services5.arcgis.com/SaBe5HMtmnbqSWlu/arcgis/rest/services/Iranian_and_Middle_East_Activity_2022_to_2023/FeatureServer
- Layer: `Syrian Militia Disposition 2023` (`esriGeometryPoint`)
- Owner: `dmealie_understandingwar`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
