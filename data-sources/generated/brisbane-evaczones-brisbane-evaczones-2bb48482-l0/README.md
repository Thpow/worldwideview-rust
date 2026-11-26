# Brisbane EvacZones

WorldWideView Rust data-source package for `arcgis.2bb484825427.l0`.

ArcGIS FeatureServer layer 'Brisbane_EvacZones' from 'Brisbane_EvacZones'. This dataset, created in June 2013, provides an indication of the likelihood of a flood occurring from storm tide inside the Brisbane City Council local government area

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2bb4848254274a53aa99103abe18bc95
- Service: https://services1.arcgis.com/vkTwD8kHw2woKBqV/arcgis/rest/services/Brisbane_EvacZones/FeatureServer
- Layer: `Brisbane_EvacZones` (`esriGeometryPolygon`)
- Owner: `SDCCPlanning_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
