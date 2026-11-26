# Overlayed Features

WorldWideView Rust data-source package for `arcgis.262e2255d85a.l0`.

ArcGIS FeatureServer layer 'OverlayedFeatures' from '19170505_solar_farm_part_4_(flood_zone)'. Feature layer generated from Overlay layers

- ArcGIS item: https://www.arcgis.com/home/item.html?id=262e2255d85a4a98a126cb89ae0297e7
- Service: https://services5.arcgis.com/eUojMuy5Eg30NbG6/arcgis/rest/services/19170505_solar_farm_part_4_(flood_zone)/FeatureServer
- Layer: `OverlayedFeatures` (`esriGeometryPolygon`)
- Owner: `19170505_OxfordBrookes`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
