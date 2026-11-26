# FCC Tracts

WorldWideView Rust data-source package for `arcgis.4d9146b87382.l1`.

ArcGIS FeatureServer layer 'FCC_Tracts' from 'FCC_Tracts'. Census Tracts with FCC data and rural urban/tribal designations

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4d9146b8738243b5960a84df9e0d9de3
- Service: https://services2.arcgis.com/buDQRYSmUeo4MYAi/arcgis/rest/services/FCC_Tracts/FeatureServer
- Layer: `FCC_Tracts` (`esriGeometryPolygon`)
- Owner: `charles.brasher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
