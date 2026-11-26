# Stream Order Land Use Type for Upper Mojave River Basin Watershed CA — Deep Creek Gauge

WorldWideView Rust data-source package for `arcgis.470c4cc2957a.l8`.

ArcGIS FeatureServer layer 'Deep Creek Gauge' from 'Stream Order _ Land Use Type for Upper Mojave River Basin Watershed_ CA_WFL1'. First deliverable for our final project for GIS & Watershed Systems; this map displays the Upper Mojave River Basin Watershed area using the Deep River gauge location. Stream order, stream lines, and NLDC Land Cover data is displayed.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=470c4cc2957a4558ad06d099e6cc966d
- Service: https://services5.arcgis.com/wXYNaciObHUosEnt/arcgis/rest/services/Stream_Order___Land_Use_Type_for_Upper_Mojave_River_Basin_Watershed__CA_WFL1/FeatureServer
- Layer: `Deep Creek Gauge` (`esriGeometryPoint`)
- Owner: `jetoyama2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
