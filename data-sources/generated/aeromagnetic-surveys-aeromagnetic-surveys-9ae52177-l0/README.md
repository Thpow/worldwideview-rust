# Aeromagnetic Surveys

WorldWideView Rust data-source package for `arcgis.9ae521774561.l0`.

ArcGIS FeatureServer layer 'aeromagnetic_surveys' from 'Aeromagnetic Surveys'. Flight lines for aeromagnetic surveys archived at NOAA's National Centers for Environmental Information (NCEI).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9ae5217745614e5c824ee089440394be
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/aeromagnetic_surveys/FeatureServer
- Layer: `aeromagnetic_surveys` (`esriGeometryPolyline`)
- Owner: `ncei_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
