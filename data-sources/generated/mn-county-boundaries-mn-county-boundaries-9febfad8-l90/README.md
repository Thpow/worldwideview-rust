# mn county boundaries

WorldWideView Rust data-source package for `arcgis.9febfad8079e.l90`.

ArcGIS FeatureServer layer 'mn_county_boundaries' from 'mn_county_boundaries'. This layer exists to facilitate integration between county and PLS data sets. Used also as the basis for county-based tiling schemes with DNR's GIS Core datbase. The state border contained within the layer is used in numerous DNR data sets.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9febfad8079e4a3cba209027a6ca9748
- Service: https://services3.arcgis.com/s5QHcodDLyX35cD2/arcgis/rest/services/mn_county_boundaries/FeatureServer
- Layer: `mn_county_boundaries` (`esriGeometryPolygon`)
- Owner: `matthewhollandarcadia`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
