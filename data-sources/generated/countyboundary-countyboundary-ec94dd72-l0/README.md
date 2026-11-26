# County Boundary (gisupdates Santa Rosa GIS)

WorldWideView Rust data-source package for `arcgis.ec94dd72b772.l0`.

ArcGIS FeatureServer layer 'CountyBoundary' from 'CountyBoundary'. evacuation zones

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ec94dd72b772461c9e13046b0364e9e7
- Service: https://services.arcgis.com/Eg4L1xEv2R3abuQd/arcgis/rest/services/CountyBoundary/FeatureServer
- Layer: `CountyBoundary` (`esriGeometryPolygon`)
- Owner: `gisupdates_SantaRosaGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
