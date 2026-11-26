# Metallic Mineral Occurrences WebM

WorldWideView Rust data-source package for `arcgis.03e70febc476.l0`.

ArcGIS FeatureServer layer 'Metallic_Mineral_Occurrences__WebM' from 'Metallic Mineral Occurrences (DIG 2019-0026)'. To provide data of metallic minerals occurrences found throughout almost 100 years of mineral exploration in the province. Data were updated from previous compilations to support Map 590 - Minerals of Alberta and update the Alberta Interactive Minerals Map (AIMM).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=03e70febc47647cba53a4e97b2b80957
- Service: https://services2.arcgis.com/jQV6VMr2Loovu7GU/arcgis/rest/services/Metallic_Mineral_Occurrences/FeatureServer
- Layer: `Metallic_Mineral_Occurrences__WebM` (`esriGeometryPoint`)
- Owner: `alberta-geological-survey`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
