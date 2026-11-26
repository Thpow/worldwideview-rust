# U.S. State Submerged Lands

WorldWideView Rust data-source package for `arcgis.dd9c71709534.l0`.

ArcGIS FeatureServer layer 'US State Submerged Lands' from 'U.S. State Submerged Lands'. The federal Submerged Lands Act granted the seabed and waters that are within a state’s boundaries; the territorial sea is a maritime zone recognized under international law.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dd9c717095344b41849de70192a40bb1
- Service: https://coast.noaa.gov/arcgis/rest/services/Hosted/USStateSubmergedLands/FeatureServer
- Layer: `US State Submerged Lands` (`esriGeometryPolygon`)
- Owner: `marinecadastre_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
