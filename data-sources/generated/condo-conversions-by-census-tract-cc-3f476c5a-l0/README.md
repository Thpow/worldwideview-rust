# Condo Conversions by Census Tract

WorldWideView Rust data-source package for `arcgis.3f476c5aeb02.l0`.

ArcGIS FeatureServer layer 'CC' from 'Condo Conversions by Census Tract'. Displacement risk indicator showing the number of housing units subject to conversion into condominiums summarized at the census tract level; available for every year from 2004 through the most recent year of available data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3f476c5aeb0244498bcd0621571e3e19
- Service: https://services.arcgis.com/ZOyb2t4B0UYuYNYH/arcgis/rest/services/CC/FeatureServer
- Layer: `CC` (`esriGeometryPolygon`)
- Owner: `Planning_SeattleCityGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
