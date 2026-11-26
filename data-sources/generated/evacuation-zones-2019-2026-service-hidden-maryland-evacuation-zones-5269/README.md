# Maryland Evacuation Zones

WorldWideView Rust data-source package for `arcgis.52690c2f54ef.l0`.

ArcGIS FeatureServer layer 'Maryland Evacuation Zones' from 'Evacuation Zones 2019-2026 Service (Hidden)'. 2019 HES Evacuation Zones Split By County

- ArcGIS item: https://www.arcgis.com/home/item.html?id=52690c2f54ef496f8ef1129267a0a1de
- Service: https://services.arcgis.com/njFNhDsUCentVYJW/arcgis/rest/services/Evacuation_Zones_2019_ServiceHidden/FeatureServer
- Layer: `Maryland Evacuation Zones` (`esriGeometryPolygon`)
- Owner: `GIS.MDEM@maryland.gov_maryland`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
