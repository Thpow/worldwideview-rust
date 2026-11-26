# PAD-US Boundary Layers — 2015 LCC WMAS

WorldWideView Rust data-source package for `arcgis.cd3da68f951f.l0`.

ArcGIS FeatureServer layer '2015_LCC_WMAS' from 'PAD-US Boundary Layers'. Various geographic extents for use in the PAD-US Explorer application.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cd3da68f951f43baa3ab83b78312fa0d
- Service: https://services.arcgis.com/v01gqwM5QqNysAAi/arcgis/rest/services/AtB_Boundary_Layers/FeatureServer
- Layer: `2015_LCC_WMAS` (`esriGeometryPolygon`)
- Owner: `sboyer@usgs.gov_USGS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
