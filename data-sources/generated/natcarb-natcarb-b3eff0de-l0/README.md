# natcarb

WorldWideView Rust data-source package for `arcgis.b3eff0ded5ef.l0`.

ArcGIS FeatureServer layer 'natcarb' from 'natcarb'. This dataset provides a single, seamless spatial database of carbon storage potentials for oil and gas reservoirs across the USA and Canada compiled from regional datasets created by RCSPs and the KGS. Storage resource estimates are based on physically accessible CO2 storage pore volume within subsurface geologic formations, and on the assumption t

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b3eff0ded5ef42cfad634b33d86400e1
- Service: https://services.arcgis.com/jDGuO8tYggdCCnUJ/arcgis/rest/services/natcarb/FeatureServer
- Layer: `natcarb` (`esriGeometryPolygon`)
- Owner: `intern_ft`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
