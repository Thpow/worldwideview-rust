# Fiona Windthrow

WorldWideView Rust data-source package for `arcgis.e07351ed1c00.l0`.

ArcGIS FeatureServer layer 'Fiona Windthrow' from 'FionaWindthrow'. Obvious windthrow damage and salvaged (post hurricane) or severely damaged areas in predominantly softwood stands as observed in 1.5m SPOT satellite imagery.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e07351ed1c0046d7b12249973397deba
- Service: https://services5.arcgis.com/nzAeWJfcnU83PHsG/arcgis/rest/services/FionaWindthrow/FeatureServer
- Layer: `Fiona Windthrow` (`esriGeometryPolygon`)
- Owner: `NSDNR_Forestry`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
