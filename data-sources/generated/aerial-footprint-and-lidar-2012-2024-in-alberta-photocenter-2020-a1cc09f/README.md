# PhotoCenter 2020

WorldWideView Rust data-source package for `arcgis.a1cc09fa2f10.l3`.

ArcGIS FeatureServer layer 'PhotoCenter_2020' from 'Aerial Footprint and LiDAR 2012 - 2024  in Alberta'. This is a layer shows the footprints of aerial imagery collected by the Government Of Alberta in 2012 to 2020.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a1cc09fa2f1040488ce371fe1d1aee49
- Service: https://services3.arcgis.com/mSGO1HzZze9kkZcj/arcgis/rest/services/AT_Photo_Indea_WFL1/FeatureServer
- Layer: `PhotoCenter_2020` (`esriGeometryPoint`)
- Owner: `Nitin.Kulkarni_ABTRANS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
