# Historic Bathymetry Maps — Historic Bathymetry Index

WorldWideView Rust data-source package for `arcgis.19b6e1fbfba8.l0`.

ArcGIS FeatureServer layer 'HistoricBathymetryIndex' from 'Historic Bathymetry Maps'. To access lake maps zoom in on the map and click a lake. Map download links will appear in the pop-up box. This data should never be used for navigation.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=19b6e1fbfba846cd80a11acda6b9e1d4
- Service: https://services1.arcgis.com/TJH5KDher0W13Kgo/arcgis/rest/services/Historic_Bathymetry_Index/FeatureServer
- Layer: `HistoricBathymetryIndex` (`esriGeometryPolygon`)
- Owner: `OntarioProvincialMapping`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
