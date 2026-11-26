# Seabirds - Survey Sample Locations

WorldWideView Rust data-source package for `arcgis.2d8cb3f7564b.l0`.

ArcGIS FeatureServer layer 'Seabirds - Survey Sample Locations' from 'Seabirds - Survey Sample Locations'. Seabird sightings data extracted by NOAA NCCOS from the Manomet Bird Observatory’s (MBO, now the Manomet Center for Conservation Sciences, or MCCS) Cetacean and Seabird Assessment Program.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2d8cb3f7564b435faafd2ee978eb4e90
- Service: https://services2.arcgis.com/okXm0pb6aWH6XOGI/arcgis/rest/services/Seabrd_SampleLocations_MBO/FeatureServer
- Layer: `Seabirds - Survey Sample Locations` (`esriGeometryPoint`)
- Owner: `NYSDOS_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
