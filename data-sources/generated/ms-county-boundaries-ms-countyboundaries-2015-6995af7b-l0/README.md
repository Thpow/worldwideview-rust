# MS County Boundaries — MS County Boundaries 2015

WorldWideView Rust data-source package for `arcgis.6995af7b8df6.l0`.

ArcGIS FeatureServer layer 'MS_CountyBoundaries_2015' from 'MS County Boundaries'. This Feature Layer is of the county boundaries of the State of Mississippi.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6995af7b8df64ea49bdd922da77404a9
- Service: https://services1.arcgis.com/fI7ToVSY6ywRM8Si/arcgis/rest/services/MS_County_Boundaries_NEW/FeatureServer
- Layer: `MS_CountyBoundaries_2015` (`esriGeometryPolygon`)
- Owner: `cdsmith@mema.ms.gov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
