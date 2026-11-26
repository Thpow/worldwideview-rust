# RAWS NW — RAWS ORWA

WorldWideView Rust data-source package for `arcgis.0f6cf212aa74.l12`.

ArcGIS FeatureServer layer 'RAWS_ORWA' from 'RAWS_NW'. Northwest RAWS (Remote Automated Weather Stations). RAWS are symbolized by Key and Non-Key. Last updated April 2022.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0f6cf212aa7442679e4245ef5b3c287b
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/NW_RAWS/FeatureServer
- Layer: `RAWS_ORWA` (`esriGeometryPoint`)
- Owner: `nwcc.gis_nifc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
