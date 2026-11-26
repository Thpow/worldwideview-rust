# Trout Stream Classifications

WorldWideView Rust data-source package for `arcgis.1bd26d67e69d.l0`.

ArcGIS FeatureServer layer 'Stream Classifications' from 'Trout_Stream_Classifications'. This data set provides an indication of cold-water fisheries productivity as per the ranges detailed in the Description.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1bd26d67e69d4d06ad64803c72d03181
- Service: https://services6.arcgis.com/cWzdqIyxbijuhPLw/arcgis/rest/services/Stream_Classifications/FeatureServer
- Layer: `Stream Classifications` (`esriGeometryPolyline`)
- Owner: `WyomingGameAndFish@wgfd`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
