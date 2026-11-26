# MDOT SHA NPDES Stormwater Management Facilities (Swmfac) — VW Swmfac FLAT

WorldWideView Rust data-source package for `arcgis.d588b42cc24f.l0`.

ArcGIS FeatureServer layer 'VW_SWMFAC_FLAT' from 'MDOT SHA NPDES Stormwater Management Facilities (SWMFAC)'. A simplified NPDES Stormwater Management Facilities (SWMFAC) dataset, which represents physical stormwater facilities that accept drainage from SHA facilities. They include, but are not limited to, ponds, wetlands, infiltration practices, filtration practices, and ESD BMPs.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d588b42cc24f4ef48235a86259da3270
- Service: https://maps.roads.maryland.gov/arcgis/rest/services/NPDES/NPDES_Simple_SWMFAC_Maryland_MDOTSHA/FeatureServer
- Layer: `VW_SWMFAC_FLAT` (`esriGeometryPolygon`)
- Owner: `elliott.plack2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
