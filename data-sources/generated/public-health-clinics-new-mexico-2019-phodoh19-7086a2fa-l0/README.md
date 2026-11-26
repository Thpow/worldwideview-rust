# Public Health Clinics, New Mexico, 2019 — Phodoh19

WorldWideView Rust data-source package for `arcgis.7086a2fa3843.l0`.

ArcGIS FeatureServer layer 'PHODOH19' from 'Public Health Clinics, New Mexico, 2019'. Site locations of 66 New Mexico Department of Health Public Health Offices (clinics and satellite sites) as of July 2019, with contact info and hours of operation for clinical services.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7086a2fa384344d0b5f41f0f04bb70d5
- Service: https://services.arcgis.com/LGtNQDlIZBdntoA9/arcgis/rest/services/PHODOH19/FeatureServer
- Layer: `PHODOH19` (`esriGeometryPoint`)
- Owner: `EMcRae_NMCDC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
