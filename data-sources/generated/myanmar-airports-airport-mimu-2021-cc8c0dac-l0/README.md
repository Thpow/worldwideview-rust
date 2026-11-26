# Myanmar Airports — Airport MIMU 2021

WorldWideView Rust data-source package for `arcgis.cc8c0dac3a83.l0`.

ArcGIS FeatureServer layer 'Airport_MIMU_2021' from 'Myanmar Airports'. Location of Airports in Myanmar. Attributes include airport Identification, airport Condition(Active, Not Active, Not Useabel and Military Base ).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cc8c0dac3a834336bf1274655c6bf94d
- Service: https://services6.arcgis.com/cNDCgk1JvyCTzUa8/arcgis/rest/services/Airport_MIMU_2021/FeatureServer
- Layer: `Airport_MIMU_2021` (`esriGeometryPoint`)
- Owner: `mimuwebgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
