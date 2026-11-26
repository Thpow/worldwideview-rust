# El Nino — El Nino currents

WorldWideView Rust data-source package for `arcgis.fd977556a0cc.l2`.

ArcGIS FeatureServer layer 'El Nino currents' from 'El_Nino'. Ocean Currents during the El Nino condition on the Pacific Ocean.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fd977556a0cc464489908e3cbb7e9268
- Service: https://services.arcgis.com/6DIQcwlPy8knb6sg/arcgis/rest/services/El_Nino/FeatureServer
- Layer: `El Nino currents` (`esriGeometryPolyline`)
- Owner: `Witek`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
