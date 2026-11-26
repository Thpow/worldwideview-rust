# Mineral Occurrences

WorldWideView Rust data-source package for `arcgis.c55c30cc931f.l0`.

ArcGIS FeatureServer layer 'Mineral Occurrences' from 'Mineral Occurrences'. To provide data of minerals occurrences found throughout almost 100 years of mineral exploration in the province as well as reported by government and industry in Alberta. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c55c30cc931f4c6089080f2b20afaf1e
- Service: https://services2.arcgis.com/jQV6VMr2Loovu7GU/arcgis/rest/services/Mineral_Occurrences/FeatureServer
- Layer: `Mineral Occurrences` (`esriGeometryPoint`)
- Owner: `alberta-geological-survey`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
