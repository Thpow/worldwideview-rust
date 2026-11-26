# California Statewide Index of Historical USGS 24K/7.5-Minute Quad/Topo Maps: California Statewide Index of Historical US

WorldWideView Rust data-source package for `arcgis.29fb35a2a3f4.l0`.

ArcGIS FeatureServer layer 'California Statewide Index of Historical USGS 24K/7.5-Minute Quad/Topo Maps' from 'California Statewide Index of Historical USGS 24K/7.5-Minute Quad/Topo Maps'. Determine map names and spatial extents for the U.S. Geological Survey 1:24,000-scale "historical" series. The corners of these maps (as reflected in this index) are typically based on NAD27 even values, i.e. 40 deg lat, 120 deg lon as located in NAD27 even though this dataset is stored in NAD83. This is why when compared to newer USGS maps based o

- ArcGIS item: https://www.arcgis.com/home/item.html?id=29fb35a2a3f444a88966592b6ee0d3a4
- Service: https://services2.arcgis.com/Uq9r85Potqm3MfRV/arcgis/rest/services/quad24k_polygon_wm/FeatureServer
- Layer: `California Statewide Index of Historical USGS 24K/7.5-Minute Quad/Topo Maps` (`esriGeometryPolygon`)
- Owner: `cdfwgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
