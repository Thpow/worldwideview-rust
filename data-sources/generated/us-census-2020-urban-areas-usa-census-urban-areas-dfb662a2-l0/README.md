# US Census 2020 Urban Areas — USA Census Urban Areas

WorldWideView Rust data-source package for `arcgis.dfb662a265d1.l0`.

ArcGIS FeatureServer layer 'USA Census Urban Areas' from 'US Census 2020 Urban Areas'. This layer presents the 2020 Census Urbanized Areas for the United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dfb662a265d1468fb5639f6f5365067c
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_Census_Urban_Areas/FeatureServer
- Layer: `USA Census Urban Areas` (`esriGeometryPolygon`)
- Owner: `rozekc_washtenaw`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
