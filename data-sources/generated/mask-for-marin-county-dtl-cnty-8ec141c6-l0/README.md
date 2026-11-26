# Mask for Marin County — dtl cnty

WorldWideView Rust data-source package for `arcgis.8ec141c61f14.l0`.

ArcGIS FeatureServer layer 'dtl_cnty' from 'Mask for Marin County'. This layer presents the USA 2020 County (or County Equivalent) boundaries of the United States in the 50 states and the District of Columbia. Attribute fields include total population.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8ec141c61f144910b01b1999a3bb22e0
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_Census_Counties/FeatureServer
- Layer: `dtl_cnty` (`esriGeometryPolygon`)
- Owner: `OEM_MarinCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
