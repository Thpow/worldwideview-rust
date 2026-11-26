# USGS NSHM Features — Puerto Rico

WorldWideView Rust data-source package for `arcgis.503eacf912ca.l1`.

ArcGIS FeatureServer layer 'Earthquake Geology Site Information: Puerto Rico' from 'USGS NSHM Features'. A collection of points, lines, and polygons from the recent (2023 and 2025) updates to the U.S. National Seismic Hazard Model

- ArcGIS item: https://www.arcgis.com/home/item.html?id=503eacf912ca40d192fa616644b541a9
- Service: https://services.arcgis.com/v01gqwM5QqNysAAi/arcgis/rest/services/USGS_NSHM_Features/FeatureServer
- Layer: `Earthquake Geology Site Information: Puerto Rico` (`esriGeometryPoint`)
- Owner: `rschmitt@usgs.gov_USGS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
