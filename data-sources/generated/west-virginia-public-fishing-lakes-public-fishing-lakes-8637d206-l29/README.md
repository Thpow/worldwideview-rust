# West Virginia Public Fishing Lakes

WorldWideView Rust data-source package for `arcgis.8637d206ea25.l29`.

ArcGIS FeatureServer layer 'Public Fishing Lakes' from 'West Virginia Public Fishing Lakes'. This dataset represents a polygon layer of all lakes in West Virginia that are open for public recreation. It includes detailed information about the lake names, sizes, districts, stocking codes, special regulation codes, consumption advisories, ownership, bathymetry status, game fish species, and other relevant attributes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8637d206ea254320881a7551f76493ec
- Service: https://services9.arcgis.com/SQbkdxLkuQJuLGtx/arcgis/rest/services/West_Virginia_Public_Fishing_Lakes/FeatureServer
- Layer: `Public Fishing Lakes` (`esriGeometryPolygon`)
- Owner: `bbachman_WVDNR`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
