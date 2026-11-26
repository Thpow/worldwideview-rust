# Marine Highways

WorldWideView Rust data-source package for `arcgis.2f8f522f630e.l0`.

ArcGIS FeatureServer layer 'Marine Highways' from 'Marine Highways'. This data provides users with information about the marine highway locations for national and regional analysis applications.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2f8f522f630e4cf5b754ab9e4b64e37e
- Service: https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/NTAD_Marine_Highways/FeatureServer
- Layer: `Marine Highways` (`esriGeometryPolyline`)
- Owner: `USDOT_BTS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
