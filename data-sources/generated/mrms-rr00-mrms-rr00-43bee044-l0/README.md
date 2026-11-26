# MRMS_RR00: MRMS_RR00

WorldWideView Rust data-source package for `arcgis.43bee044953d.l0`.

ArcGIS FeatureServer layer 'MRMS_RR00' from 'MRMS_RR00'. Multi-radar Muliti-sensor (MRMS) Rainfall Rates exceeding several inches (currently 3"/hour) per hour.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=43bee044953d4811a3b96bc04d7128d4
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/MRMS_RR00/FeatureServer
- Layer: `MRMS_RR00` (`esriGeometryPoint`)
- Owner: `NWS.SRH.DTM_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
