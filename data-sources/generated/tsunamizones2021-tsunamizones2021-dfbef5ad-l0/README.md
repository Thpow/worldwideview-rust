# Tsunami Zones2021

WorldWideView Rust data-source package for `arcgis.dfbef5ade16f.l0`.

ArcGIS FeatureServer layer 'TsunamiZones2021' from 'TsunamiZones2021'. This dataset defines the coastal sections, tsunami warning zones, and expected maximum tsunami height for return periods of 100, 500, 1000 and 2500 years at the 50th and 84th percentile of confidence. The dataset is intended to inform tsunami hazard. It derives from the model described in Power et al. (2022).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dfbef5ade16f42ef9823f36f87e552db
- Service: https://services3.arcgis.com/v5RzLI7nHYeFImL4/arcgis/rest/services/TsunamiZones2021/FeatureServer
- Layer: `TsunamiZones2021` (`esriGeometryPolygon`)
- Owner: `EnvironmentSouthlandHazards`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
