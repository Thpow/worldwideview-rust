# Common Feature Service — Weather Stations

WorldWideView Rust data-source package for `arcgis.2fb14903c5f0.l0`.

ArcGIS FeatureServer layer 'Weather Stations' from 'COMMON_FEATURE_SERVICE'. This is the feature service intended to contain all layers "common" between the Featured Webmaps (e.g Tower Structures, Centrelines, Access Tracks) as of 05/06/2026. This feature service is intended to contain all layers identified as "Common" (layers which are present in other maps) and is in a constant state of WIP. Project Working Folder: C:\Use

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2fb14903c5f04604a00f73792afd1c77
- Service: https://services-ap1.arcgis.com/yhMGAo3mGKSAkF8m/arcgis/rest/services/20251105_COMMON_FEATURESERVICE_TEST/FeatureServer
- Layer: `Weather Stations` (`esriGeometryPoint`)
- Owner: `elena.kosh_humelinkproject`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
