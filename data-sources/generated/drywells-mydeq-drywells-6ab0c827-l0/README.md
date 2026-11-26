# Drywells: myDEQ Drywells

WorldWideView Rust data-source package for `arcgis.6ab0c827a75d.l0`.

ArcGIS FeatureServer layer 'myDEQ Drywells' from 'Drywells'. This data set is a general reference for drywells. APP program requirements apply to certain drywells and injection wells for operation and closure. An APP is required for drywells draining areas where hazardous substances are used, stored, loaded, or treated. If there is question about the status of a drywell, a Determination of Applicability Form

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6ab0c827a75d41819c5c5986e6e8290a
- Service: https://services.arcgis.com/SzoH1oFM2apCSkx3/arcgis/rest/services/Drywells/FeatureServer
- Layer: `myDEQ Drywells` (`esriGeometryPoint`)
- Owner: `adeq_gisnp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
