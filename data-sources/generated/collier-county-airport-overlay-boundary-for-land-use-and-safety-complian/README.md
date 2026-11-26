# Collier County Airport Overlay Boundary for Land Use and Safety Compliance — APO Boundary

WorldWideView Rust data-source package for `arcgis.c3ba6cdf3394.l12`.

ArcGIS FeatureServer layer 'APO_Boundary (Editable)' from 'Collier County Airport Overlay Boundary for Land Use and Safety Compliance'. Defines the outermost airport overlay boundary used to assess compliance with federal obstruction standards and support airport land use management.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c3ba6cdf3394409b927c3ab28c03b39d
- Service: https://services2.arcgis.com/SlIq32SqARUHIhSx/arcgis/rest/services/APO_Boundary/FeatureServer
- Layer: `APO_Boundary (Editable)` (`esriGeometryPolygon`)
- Owner: `CollierCountyAGOL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
