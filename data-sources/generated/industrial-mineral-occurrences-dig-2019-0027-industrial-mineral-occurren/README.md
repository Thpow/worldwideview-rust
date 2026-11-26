# Industrial Mineral Occurrences WebM

WorldWideView Rust data-source package for `arcgis.2ffffdbee3d1.l0`.

ArcGIS FeatureServer layer 'Industrial_Mineral_Occurrences__WebM' from 'Industrial Mineral Occurrences (DIG 2019-0027)'. To provide data of industrial mineral occurrences reported by government and industry in Alberta. Data were updated from previous compilations to support Map 590 - Minerals of Alberta and update the Alberta Interactive Minerals Map (AIMM).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2ffffdbee3d14c74a958d9d984bbafd7
- Service: https://services2.arcgis.com/jQV6VMr2Loovu7GU/arcgis/rest/services/Industrial_Mineral_Occurrences/FeatureServer
- Layer: `Industrial_Mineral_Occurrences__WebM` (`esriGeometryPoint`)
- Owner: `alberta-geological-survey`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
